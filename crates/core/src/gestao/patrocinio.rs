//! Story 12.4: patrocínio (FR-32). Cotas master, material esportivo,
//! secundária e naming rights, com fixo mensal, bônus por meta de colocação,
//! multa por rescisão e saída automática no rebaixamento.
//!
//! No dia 1, cada cota vaga recebe de 2 a 4 ofertas de marcas diferentes
//! (`RegrasPatrocinio::ofertas`): a líder com o valor da cota e as outras
//! abaixo dela (`variacao_bps`). O clube da IA assina a melhor na hora; o do
//! usuário escolhe qualquer oferta aberta da cota pela marca (decisão de
//! 16/12/2026, item 8) e a aceita, recusa ou negocia valor e duração até o
//! prazo. Aceitar fecha a cota; recusar fecha só a oferta escolhida, e a
//! marca recusada não volta à cota na temporada. No prazo, sem resposta, a
//! diretoria aceita a melhor que sobrou (tela 73). Os pagamentos entram no caixa na categoria
//! `Patrocinio`.
//!
//! As marcas são fictícias, montadas de partes neutras.

use serde::{Deserialize, Serialize};
use uaifoot_rules::{RegrasFinancas, RegrasPatrocinio};

use super::financas::Torneio;
use super::{ComandoGestao, PedidoClube, financas};
use crate::rng::{Sampling, SeedTree};
use crate::{
    ClubId, Command, CoreError, Date, GameEventKind, Money, SystemTag, World, par_map_sorted,
};

/// Sorteios do patrocínio sob `SystemTag::Financas`, com id = `ClubId`.
const PROPOSITO_MARCA: u32 = 3;
const PROPOSITO_NEGOCIACAO: u32 = 4;
/// As ofertas de uma leva: `PROPOSITO_OFERTAS + indice da cota` (5 a 8).
const PROPOSITO_OFERTAS: u32 = 5;
/// As metas de uma leva: `PROPOSITO_METAS + indice da cota` (9 a 12).
const PROPOSITO_METAS: u32 = 9;
/// O peso de cada competição na divisão do bônus, pela ordem de
/// [`Torneio::indice`]: a liga e as copas valem mais que o estadual.
const PESO_META: [i64; 4] = [2, 4, 3, 3];

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Cota {
    Master,
    Material,
    Secundaria,
    NamingRights,
}

impl Cota {
    pub const ALL: [Self; 4] = [
        Self::Master,
        Self::Material,
        Self::Secundaria,
        Self::NamingRights,
    ];

    pub fn indice(self) -> usize {
        self as usize
    }
}

const PREFIXOS: [&str; 12] = [
    "Aurora",
    "Serra Azul",
    "Vale Verde",
    "Ipê",
    "Cerrado",
    "Horizonte",
    "Jequitibá",
    "Rio Claro",
    "Mantiqueira",
    "Sabiá",
    "Alvorada",
    "Pequi",
];
const SUFIXOS: [[&str; 3]; 4] = [
    ["Seguros", "Crédito", "Telecom"],
    ["Sports", "Esporte", "Fut"],
    ["Alimentos", "Logística", "Energia"],
    ["Arena", "Parque", "Center"],
];

/// O nome fictício da marca `n` de uma cota.
pub fn nome_marca(cota: Cota, n: u16) -> String {
    let (p, s) = partes_do_nome(n);
    format!("{} {}", PREFIXOS[p], SUFIXOS[cota.indice()][s])
}

/// O prefixo e o sufixo do nome da marca `n`: duas marcas com as mesmas
/// partes têm o mesmo nome na cota.
fn partes_do_nome(n: u16) -> (usize, usize) {
    (usize::from(n) % PREFIXOS.len(), usize::from(n / 16) % 3)
}

/// Item 8 (16/12/2026): o que a meta de uma competição pede.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum TipoMeta {
    /// Terminar entre os `alvo` primeiros.
    Posicao,
    /// Ser campeão.
    Titulo,
    /// Chegar à fase com `alvo` clubes no mata-mata (8 = quartas de final):
    /// a classificação final ordena pela fase alcançada.
    Fase,
    /// Subir de divisão.
    Acesso,
    /// Não cair de divisão.
    NaoCair,
    /// Vencer ao menos `alvo` jogos na competição.
    Vitorias,
    /// Ter média de público de ao menos `alvo` mil pagantes e sócios nos
    /// jogos em casa da competição (o público gravado por partida).
    MediaPublico,
}

/// Item 16: a meta de uma competição disputada, com o bônus dela.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Meta {
    pub tipo: TipoMeta,
    pub alvo: u8,
    pub bonus: Money,
}

/// Os termos de um patrocínio, na proposta e no contrato.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Termos {
    pub cota: Cota,
    pub marca: u16,
    pub mensal: Money,
    pub meses: u8,
    /// Terminar a liga até esta colocação rende o `bonus` (o contrato sem
    /// `metas`, de antes do item 16).
    pub meta_posicao: u8,
    /// A soma dos bônus possíveis por temporada.
    pub bonus: Money,
    /// Item 16: uma meta por competição disputada, no índice de
    /// [`Torneio::indice`] (estadual, liga, copa, continental). Todas vazias:
    /// vale `meta_posicao`.
    #[serde(default)]
    pub metas: [Option<Meta>; 4],
    /// Paga pelo clube que rescinde.
    pub multa: Money,
    /// A divisão na assinatura: cair dela encerra o contrato.
    pub divisao: u8,
}

/// Uma proposta à espera da resposta do usuário até `prazo`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Oferta {
    pub termos: Termos,
    pub prazo: Date,
}

/// Um contrato em vigor.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Contrato {
    pub termos: Termos,
    pub meses_restantes: u8,
    /// A temporada cuja meta vale; avaliada quando ela termina.
    pub temporada: u16,
    /// Fixo e bônus já pagos.
    pub pago: Money,
}

/// Uma marca que o usuário recusou: não volta a propor à cota na temporada.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Recusa {
    pub cota: Cota,
    pub marca: u16,
    pub temporada: u16,
}

/// As cotas de um clube.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Patrocinios {
    pub contratos: Vec<Contrato>,
    /// As ofertas abertas, várias por cota, na ordem em que chegaram.
    pub ofertas: Vec<Oferta>,
    /// As marcas recusadas; só valem as da temporada atual.
    pub recusadas: Vec<Recusa>,
}

impl Patrocinios {
    pub fn contrato(&self, cota: Cota) -> Option<&Contrato> {
        self.contratos.iter().find(|c| c.termos.cota == cota)
    }

    /// A melhor oferta aberta da cota: a que a diretoria aceita no prazo.
    pub fn oferta(&self, cota: Cota) -> Option<&Oferta> {
        melhor(self.ofertas_da_cota(cota))
    }

    /// A oferta aberta da `marca` na cota: a que o
    /// `PedidoClube::ResponderPatrocinio` escolhe.
    pub fn oferta_da_marca(&self, cota: Cota, marca: u16) -> Option<&Oferta> {
        self.ofertas_da_cota(cota).find(|o| o.termos.marca == marca)
    }

    /// As ofertas abertas da cota, na ordem em que chegaram.
    pub fn ofertas_da_cota(&self, cota: Cota) -> impl Iterator<Item = &Oferta> {
        self.ofertas.iter().filter(move |o| o.termos.cota == cota)
    }

    /// A marca `n` foi recusada na cota nesta `temporada`? Compara pelo nome.
    fn recusada(&self, cota: Cota, n: u16, temporada: u16) -> bool {
        self.recusadas.iter().any(|r| {
            r.cota == cota
                && r.temporada == temporada
                && partes_do_nome(r.marca) == partes_do_nome(n)
        })
    }
}

/// O valor de um contrato pelos termos: o fixo do contrato inteiro.
pub fn valor_total(t: &Termos) -> i64 {
    t.mensal.0.saturating_mul(i64::from(t.meses))
}

/// A melhor oferta: o maior [`valor_total`]; no empate, a que chegou antes.
pub fn melhor<'a>(ofertas: impl Iterator<Item = &'a Oferta>) -> Option<&'a Oferta> {
    ofertas.fold(None, |m: Option<&Oferta>, o| match m {
        Some(x) if valor_total(&x.termos) >= valor_total(&o.termos) => Some(x),
        _ => Some(o),
    })
}

/// A resposta do usuário a uma proposta.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum RespostaPatrocinio {
    Aceitar,
    Recusar,
    /// Pede outro fixo mensal e outra duração; a marca aceita dentro da
    /// margem dela ou retira a proposta.
    Negociar {
        mensal: Money,
        meses: u8,
    },
}

/// Escritas do patrocínio, dentro de [`ComandoGestao::Patrocinio`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AcaoPatrocinio {
    Ofertar(Oferta),
    /// A marca retira a oferta (negociação acima da margem).
    RetirarOferta {
        cota: Cota,
        marca: u16,
    },
    /// O usuário recusa a oferta: ela sai e a marca não volta à cota na
    /// temporada. As outras da cota seguem abertas.
    Recusar {
        cota: Cota,
        marca: u16,
    },
    Assinar(Termos),
    /// O fixo do mês entra no caixa.
    Pagar(Cota),
    /// A meta da temporada foi avaliada: `bonus` (zero se falhou) entra no
    /// caixa e a meta passa à temporada atual.
    Meta {
        cota: Cota,
        bonus: Money,
    },
    /// O contrato acaba; `multa` sai do caixa (rescisão do usuário).
    Encerrar {
        cota: Cota,
        multa: Money,
    },
}

/// As regras de patrocínio do mundo (as do `RuleSet` de menor `id`).
pub fn regras(world: &World) -> std::borrow::Cow<'_, RegrasPatrocinio> {
    // Emprestado do mundo (chamado em laços por clube e por atleta); o padrão
    // só é montado quando o mundo não traz regras.
    world
        .regras
        .values()
        .next()
        .map_or_else(Default::default, |r| {
            std::borrow::Cow::Borrowed(&r.clubes.patrocinio)
        })
}

pub fn do_clube(world: &World, clube: ClubId) -> Patrocinios {
    world
        .gestao
        .patrocinios
        .get(&clube)
        .cloned()
        .unwrap_or_default()
}

/// A colocação final do clube na liga da melhor divisão da `temporada`
/// arquivada, e quantos clubes ela tinha.
pub fn posicao_final(world: &World, clube: ClubId, temporada: u16) -> Option<(usize, usize)> {
    let r = world.regras_carreira().ok()?;
    let s = &world.historico.recent_seasons.get(&temporada)?.summary;
    s.competitions
        .iter()
        .filter_map(|(id, c)| {
            let def = &world.competicoes.get(*id).ok()?.def;
            let d = crate::career::offers::divisao_da_competicao(def, &r.ofertas)?;
            let pos = c.classificacao.iter().position(|&k| k == clube)?;
            Some((d, pos + 1, c.classificacao.len()))
        })
        .min()
        .map(|(_, p, n)| (p, n))
}

/// Os termos que uma marca oferece hoje ao clube pela `cota`: valor pela
/// divisão, reputação e campanha da última temporada.
pub fn termos(world: &World, seed: u64, clube: ClubId, cota: Cota) -> Termos {
    let niveis = niveis(world, &mapa_de_origem(world), clube);
    termos_em(world, &niveis, seed, clube, cota)
}

/// [`termos`] com os [`Niveis`] do clube já calculados.
fn termos_em(world: &World, niveis: &Niveis, seed: u64, clube: ClubId, cota: Cota) -> Termos {
    let r = regras(world);
    let d = financas::divisao(world, clube);
    let i = cota.indice();
    let mut v = i128::from(r.mensal[i])
        * i128::from(RegrasFinancas::por_divisao(&r.divisao_bps, d))
        / 10_000;
    let rep = world.reputacao.get(&clube).copied().unwrap_or(0);
    let rep_bps = (u64::from(rep) * u64::from(r.reputacao_bps_por_ponto))
        .min(u64::from(r.reputacao_teto_bps));
    v = v * (10_000 + i128::from(rep_bps)) / 10_000;
    let campanha = world
        .season
        .checked_sub(1)
        .and_then(|t| posicao_final(world, clube, t));
    if let Some((p, n)) = campanha {
        let quarto = (n / 4).max(1);
        if p <= quarto {
            v = v * (10_000 + i128::from(r.campanha_bps)) / 10_000;
        } else if p > n - quarto {
            v = v * (10_000 - i128::from(r.campanha_bps)) / 10_000;
        }
    }
    let mensal = Money(i64::try_from(v).unwrap_or(i64::MAX));
    let mut rng = SeedTree::stream(
        seed,
        SystemTag::Financas,
        PROPOSITO_MARCA,
        world.data,
        clube.0,
        None,
    );
    let marca = rng.below(PREFIXOS.len() as u32 * 48).unwrap_or(0) as u16;
    let mut sorte = rng_metas(world, seed, clube, cota);
    let metas = sortear_metas(niveis, &mut sorte);
    com_valores(&r, cota, marca, mensal, r.meses[i], d, metas)
}

fn rng_metas(world: &World, seed: u64, clube: ClubId, cota: Cota) -> rand_chacha::ChaCha8Rng {
    SeedTree::stream(
        seed,
        SystemTag::Financas,
        PROPOSITO_METAS + cota.indice() as u32,
        world.data,
        clube.0,
        None,
    )
}

/// O `id` de origem (do pack) de cada clube, para achar os participantes de
/// uma competição. Montado uma vez por dia de patrocínio, não por clube: com
/// o pack full (8.600 clubes) montá-lo a cada chamada era quadrático.
pub type MapaDeOrigem<'a> = std::collections::BTreeMap<&'a str, ClubId>;

/// Monta o [`MapaDeOrigem`] do mundo; clubes sem origem ficam de fora.
pub fn mapa_de_origem(world: &World) -> MapaDeOrigem<'_> {
    world
        .clubes
        .iter()
        .filter_map(|(id, c)| Some((c.origem.as_ref()?.as_str(), id)))
        .collect()
}

/// Item 16: as competições que o clube disputa na temporada, uma por família
/// no índice de [`Torneio::indice`], com os participantes; na liga, a de
/// melhor divisão. Os participantes saem da definição vigente (os `id`s de
/// origem dos clubes). Para um clube só; em laço, use
/// [`competicoes_do_clube_em`] com o mapa montado uma vez.
pub fn competicoes_do_clube(
    world: &World,
    clube: ClubId,
) -> [Option<(crate::CompetitionId, Torneio, Vec<ClubId>)>; 4] {
    competicoes_do_clube_em(world, &mapa_de_origem(world), clube)
}

/// [`competicoes_do_clube`] com o mapa de origem `ids` já montado
/// ([`mapa_de_origem`]).
pub fn competicoes_do_clube_em(
    world: &World,
    ids: &MapaDeOrigem<'_>,
    clube: ClubId,
) -> [Option<(crate::CompetitionId, Torneio, Vec<ClubId>)>; 4] {
    let mut out: [Option<(crate::CompetitionId, Torneio, Vec<ClubId>)>; 4] = Default::default();
    let Some(origem) = world
        .clubes
        .get(clube)
        .ok()
        .and_then(|c| c.origem.as_ref().map(crate::Slug::as_str))
    else {
        return out;
    };
    // as vigentes do clube saem do índice do dia quando há um (`crate::indices`)
    crate::indices::para_cada_vigente(world, origem, |id, c| {
        let d = &c.def;
        let t = financas::torneio(world, d);
        let slot = &mut out[t.indice()];
        // na liga fica a melhor divisão; nas outras, a primeira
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
    });
    out
}

/// O nível do clube em cada competição que disputa (uma por família, como em
/// [`competicoes_do_clube_em`]): `(torneio, r, n)`, o `r`º em reputação de
/// `n` participantes. Perf item K: calculado uma vez por clube e reusado por
/// todas as metas sorteadas no dia, em vez de refazer as competições e a
/// ordenação a cada oferta. O quarto campo é o alvo da meta de público
/// ([`alvo_de_publico`]).
type Niveis = [Option<(Torneio, usize, usize, Option<u8>)>; 4];

/// Os [`Niveis`] do clube.
fn niveis(world: &World, ids: &MapaDeOrigem<'_>, clube: ClubId) -> Niveis {
    competicoes_do_clube_em(world, ids, clube).map(|slot| {
        let (id, t, mut clubes) = slot?;
        let rep = |k: &ClubId| world.reputacao.get(k).copied().unwrap_or(0);
        clubes.sort_by_key(|k| (std::cmp::Reverse(rep(k)), *k));
        let n = clubes.len().max(2);
        let r = clubes.iter().position(|&k| k == clube).map_or(n, |p| p + 1);
        Some((t, r, n, alvo_de_publico(world, clube, id)))
    })
}

/// O alvo da meta de média de público na competição `id`, em milhares: 5%
/// acima da média do clube em casa nela na última temporada encerrada.
/// `None` sem jogo com público gravado (o clube que subiu ou desceu fica
/// sem a meta no primeiro ano) ou com o alvo abaixo de 2 mil.
fn alvo_de_publico(world: &World, clube: ClubId, id: crate::CompetitionId) -> Option<u8> {
    let (_, h) = world.historico.recent_seasons.iter().next_back()?;
    let media = h
        .summary
        .competitions
        .get(&id)?
        .clubes
        .get(&clube)?
        .media_publico()?;
    let alvo = (media * 21 / 20 / 1_000).min(u64::from(u8::MAX));
    u8::try_from(alvo).ok().filter(|&a| a >= 2)
}

/// Item 8: a meta de cada competição que o clube disputa, sorteada entre as
/// que cabem no nível dele ali ([`Niveis`]). O bônus é preenchido por
/// [`com_valores`].
fn sortear_metas(niveis: &Niveis, rng: &mut rand_chacha::ChaCha8Rng) -> [Option<Meta>; 4] {
    let mut metas = [None; 4];
    for (i, slot) in niveis.iter().enumerate() {
        let Some(&(t, r, n, publico)) = slot.as_ref() else {
            continue;
        };
        let candidatas = metas_possiveis(t, r, n, publico);
        let Some(&(tipo, alvo)) = rng
            .below(candidatas.len() as u32)
            .ok()
            .and_then(|j| candidatas.get(j as usize))
        else {
            continue;
        };
        metas[i] = Some(Meta {
            tipo,
            alvo,
            bonus: Money::ZERO,
        });
    }
    metas
}

/// As metas que cabem a quem é o `r`º de `n` na competição `t`, com o alvo:
/// um pouco acima do esperado pela reputação, sem pedir o impossível. Na
/// liga entra a média de público, com o alvo `publico` em milhares
/// ([`alvo_de_publico`]), quando há.
fn metas_possiveis(t: Torneio, r: usize, n: usize, publico: Option<u8>) -> Vec<(TipoMeta, u8)> {
    let u8_de = |x: usize| u8::try_from(x).unwrap_or(u8::MAX);
    // terminar um quarto acima da posição esperada, entre o 2º e o penúltimo
    let posicao = (
        TipoMeta::Posicao,
        u8_de((r * 3 / 4).clamp(2, (n - 1).max(2))),
    );
    // vitórias: de 50% dos jogos (o favorito) a 20% (o último), com turno e
    // returno na liga e turno único no estadual
    let vitorias = |jogos: usize| {
        let pct = 50 - 30 * (r - 1) / (n - 1);
        (TipoMeta::Vitorias, u8_de((jogos * pct / 100).max(1)))
    };
    let mut v = Vec::new();
    match t {
        Torneio::Liga(d) => {
            v.push(posicao);
            v.push(vitorias(2 * (n - 1)));
            if r <= (n / 10).max(2) {
                v.push((TipoMeta::Titulo, 1));
            }
            // a divisão 1 não sobe; a 5 é só estadual
            if (2..=4).contains(&d) && r <= n / 3 {
                v.push((TipoMeta::Acesso, 0));
            }
            if d <= 4 && r > n / 2 {
                v.push((TipoMeta::NaoCair, 0));
            }
            if let Some(mil) = publico {
                v.push((TipoMeta::MediaPublico, mil));
            }
        }
        Torneio::Estadual => {
            v.push(posicao);
            v.push(vitorias(n - 1));
            if r <= 2 {
                v.push((TipoMeta::Titulo, 1));
            }
        }
        Torneio::Copa | Torneio::Continental => {
            // a fase do mata-mata: a potência de 2 que cobre a posição
            // esperada, ao menos a final e menos que todos
            let fase = r.next_power_of_two().clamp(2, (n / 2).max(2));
            v.push((TipoMeta::Fase, u8_de(fase)));
            if r <= 2 {
                v.push((TipoMeta::Titulo, 1));
            }
        }
    }
    v
}

/// Item 16: a meta `m` da família `indice` foi cumprida na `temporada`
/// arquivada? Acesso e queda comparam a divisão de hoje (já na temporada
/// seguinte) com a da liga disputada.
pub fn meta_cumprida(
    world: &World,
    clube: ClubId,
    temporada: u16,
    indice: usize,
    m: &Meta,
) -> bool {
    let Some(h) = world.historico.recent_seasons.get(&temporada) else {
        return false;
    };
    let disputada = h
        .summary
        .competitions
        .iter()
        .filter_map(|(id, c)| {
            let t = financas::torneio(world, &world.competicoes.get(*id).ok()?.def);
            let pos = c.classificacao.iter().position(|&k| k == clube)? + 1;
            (t.indice() == indice).then_some((t, pos, c))
        })
        .min_by_key(|(t, _, _)| *t);
    let Some((t, pos, c)) = disputada else {
        return false;
    };
    let hoje = financas::divisao(world, clube);
    let alvo = usize::from(m.alvo);
    match (m.tipo, t) {
        (TipoMeta::Posicao | TipoMeta::Fase, _) => pos <= alvo,
        (TipoMeta::Titulo, _) => c.campeao == Some(clube),
        (TipoMeta::Vitorias, _) => c
            .clubes
            .get(&clube)
            .is_some_and(|s| usize::from(s.vitorias) >= alvo),
        (TipoMeta::MediaPublico, _) => c
            .clubes
            .get(&clube)
            .and_then(crate::competitions::history::ClubStats::media_publico)
            .is_some_and(|media| media >= u64::from(m.alvo) * 1_000),
        (TipoMeta::Acesso, Torneio::Liga(d)) => hoje < d,
        (TipoMeta::NaoCair, Torneio::Liga(d)) => hoje <= d,
        (TipoMeta::Acesso | TipoMeta::NaoCair, _) => false,
    }
}

/// O bônus que o contrato ganhou na temporada `c.temporada`, que acabou: a
/// soma das metas cumpridas ou, no contrato sem metas, o da colocação.
pub fn bonus_da_temporada(world: &World, clube: ClubId, c: &Contrato) -> Money {
    if c.termos.metas.iter().all(Option::is_none) {
        let bateu = posicao_final(world, clube, c.temporada)
            .is_some_and(|(pos, _)| pos <= usize::from(c.termos.meta_posicao));
        return if bateu { c.termos.bonus } else { Money::ZERO };
    }
    c.termos
        .metas
        .iter()
        .enumerate()
        .filter_map(|(i, m)| m.filter(|m| meta_cumprida(world, clube, c.temporada, i, m)))
        .fold(Money::ZERO, |a, m| a.saturating_add(m.bonus))
}

/// A leva de ofertas que a `cota` vaga do clube recebe hoje, a líder
/// primeiro. A líder tem os [`termos`] da cota; cada outra, de outra marca,
/// sai de `10_000 - variacao_bps` a `10_000` pontos-base dela, com a mesma
/// duração, meta e proporções de bônus e multa. O número vem de
/// `RegrasPatrocinio::ofertas`. Marcas recusadas na temporada ficam de fora.
/// Vazia se a cota não vale nada para o clube.
pub fn ofertas(world: &World, seed: u64, clube: ClubId, cota: Cota) -> Vec<Termos> {
    let niveis = niveis(world, &mapa_de_origem(world), clube);
    ofertas_em(world, &niveis, seed, clube, cota)
}

/// [`ofertas`] com os [`Niveis`] do clube já calculados.
fn ofertas_em(world: &World, niveis: &Niveis, seed: u64, clube: ClubId, cota: Cota) -> Vec<Termos> {
    let r = regras(world);
    let base = termos_em(world, niveis, seed, clube, cota);
    if base.mensal.0 <= 0 {
        return Vec::new();
    }
    let p = do_clube(world, clube);
    let mut rng = SeedTree::stream(
        seed,
        SystemTag::Financas,
        PROPOSITO_OFERTAS + cota.indice() as u32,
        world.data,
        clube.0,
        None,
    );
    let (min, max) = (r.ofertas.0.max(1), r.ofertas.1.max(r.ofertas.0.max(1)));
    let n = min + rng.below(u32::from(max - min) + 1).unwrap_or(0) as u8;
    let mut sorte = rng_metas(world, seed, clube, cota);
    let mut out: Vec<Termos> = Vec::with_capacity(usize::from(n));
    // as marcas seguem a da líder; cada passo troca o prefixo do nome
    let candidatas = (0..PREFIXOS.len() as u16 * 48).map(|j| base.marca.wrapping_add(j));
    for marca in candidatas {
        if out.len() >= usize::from(n) {
            break;
        }
        let repetida = out
            .iter()
            .any(|t| partes_do_nome(t.marca) == partes_do_nome(marca));
        if repetida || p.recusada(cota, marca, world.season) {
            continue;
        }
        let mensal = if out.is_empty() {
            base.mensal
        } else {
            let corte = i64::from(rng.below(u32::from(r.variacao_bps) + 1).unwrap_or(0));
            Money(base.mensal.0.saturating_mul(10_000 - corte.min(10_000)) / 10_000)
        };
        // a líder fica com as metas da base; cada outra marca sorteia as suas
        let metas = if out.is_empty() {
            base.metas
        } else {
            sortear_metas(niveis, &mut sorte)
        };
        out.push(com_valores(
            &r,
            cota,
            marca,
            mensal,
            base.meses,
            base.divisao,
            metas,
        ));
    }
    out
}

/// Os termos com o fixo `mensal`: o bônus de `bonus_meses` do fixo dividido
/// entre as `metas` pelos [`PESO_META`] das competições.
fn com_valores(
    r: &RegrasPatrocinio,
    cota: Cota,
    marca: u16,
    mensal: Money,
    meses: u8,
    d: u8,
    mut metas: [Option<Meta>; 4],
) -> Termos {
    let bonus = mensal.0.saturating_mul(i64::from(r.bonus_meses));
    let pesos: i64 = (0..4)
        .filter(|&i| metas[i].is_some())
        .map(|i| PESO_META[i])
        .sum();
    for (i, m) in metas.iter_mut().enumerate() {
        if let Some(m) = m {
            m.bonus = Money(bonus.saturating_mul(PESO_META[i]) / pesos.max(1));
        }
    }
    Termos {
        cota,
        marca,
        mensal,
        meses,
        meta_posicao: RegrasFinancas::por_divisao(&r.meta_posicao, d),
        bonus: Money(bonus),
        multa: Money(mensal.0.saturating_mul(i64::from(r.multa_meses))),
        divisao: d,
        metas,
    }
}

/// Confere o pedido do usuário ao entrar na fila.
pub fn validar(world: &World, pedido: &PedidoClube) -> Result<(), CoreError> {
    let invalido = |motivo| Err(CoreError::AcaoInvalida { motivo });
    let clube = pedido.clube();
    if super::clube_do_usuario(world) != Some(clube) {
        return invalido("patrocínio só do clube do técnico");
    }
    let p = do_clube(world, clube);
    match *pedido {
        PedidoClube::ResponderPatrocinio {
            cota,
            marca,
            resposta,
            ..
        } => {
            if p.oferta_da_marca(cota, marca).is_none() {
                return invalido("sem proposta dessa marca para a cota");
            }
            let r = regras(world);
            if let RespostaPatrocinio::Negociar { mensal, meses } = resposta
                && (mensal.0 <= 0 || !(r.meses_min..=r.meses_max).contains(&meses))
            {
                return invalido("valor ou duração fora da faixa");
            }
            Ok(())
        }
        PedidoClube::RescindirPatrocinio { cota, .. } => {
            let Some(c) = p.contrato(cota) else {
                return invalido("sem contrato na cota");
            };
            let caixa = world
                .gestao
                .financas
                .get(&clube)
                .map_or(Money::ZERO, |f| f.caixa);
            if caixa < c.termos.multa {
                return invalido("caixa insuficiente para a multa");
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn cmd(clube: ClubId, acao: AcaoPatrocinio) -> Command {
    Command::Gestao(ComandoGestao::Patrocinio { clube, acao })
}

/// O dia do patrocínio, na etapa `Club`.
pub(crate) fn diario(world: &World, seed: u64, out: &mut Vec<Command>) {
    let r = regras(world);
    let usuario = super::clube_do_usuario(world);
    // as ofertas só saem no dia 1: só então vale montar o mapa de origem
    let ids = if world.data.day() == 1 {
        mapa_de_origem(world)
    } else {
        MapaDeOrigem::new()
    };
    // as cotas respondidas hoje: a resposta vale mais que o prazo
    let mut respondidas: Vec<(ClubId, Cota)> = Vec::new();
    for p in super::pedidos_de_hoje(world) {
        match *p {
            PedidoClube::ResponderPatrocinio {
                clube,
                cota,
                marca,
                resposta,
            } => {
                respondidas.push((clube, cota));
                responder(world, seed, &r, clube, cota, marca, resposta, out);
            }
            PedidoClube::RescindirPatrocinio { clube, cota } => {
                if let Some(c) = do_clube(world, clube).contrato(cota) {
                    let multa = c.termos.multa;
                    out.push(cmd(clube, AcaoPatrocinio::Encerrar { cota, multa }));
                }
            }
            _ => {}
        }
    }
    // perf item K: cada clube só lê o mundo, e os sorteios usam a stream do
    // próprio clube (`SeedTree` com o `ClubId`): o resultado não depende da
    // ordem, e os comandos voltam na ordem de id dos clubes
    // item L: fora do dia 1 (pagamento e ofertas do mês, para todos), o
    // clube não visto só confere prazos e metas no seu dia da semana; o que
    // ele confere não vence de um dia para o outro (prazo vencido e meta da
    // temporada passada continuam lá), então sai só alguns dias depois
    let mensal = world.data.day() == 1;
    let clubes: Vec<ClubId> = world
        .gestao
        .financas
        .keys()
        .copied()
        .filter(|&c| mensal || crate::indices::roda_hoje(world, c))
        .collect();
    let por_clube = par_map_sorted(&clubes, |&clube| {
        let mut out = Vec::new();
        let p = do_clube(world, clube);
        let roda = !mensal || crate::indices::roda_hoje(world, clube);
        // o mesmo que `prioridade_do_clube`, sem varrer tecnicos e contratos por clube
        let prioridade = if usuario == Some(clube) {
            crate::EventPriority::Feed
        } else {
            crate::EventPriority::Silencioso
        };
        // prazo vencido sem resposta: a diretoria aceita a melhor da cota
        for cota in Cota::ALL.into_iter().filter(|_| roda) {
            let vencidas = p.ofertas_da_cota(cota).filter(|o| o.prazo < world.data);
            if let Some(o) = melhor(vencidas)
                && !respondidas.contains(&(clube, cota))
            {
                out.push(cmd(clube, AcaoPatrocinio::Assinar(o.termos)));
            }
        }
        // a meta da temporada que terminou
        for c in p
            .contratos
            .iter()
            .filter(|c| roda && c.temporada < world.season)
        {
            let bonus = bonus_da_temporada(world, clube, c);
            let cota = c.termos.cota;
            out.push(cmd(clube, AcaoPatrocinio::Meta { cota, bonus }));
            if bonus.0 > 0 {
                out.push(Command::Emit {
                    priority: prioridade,
                    kind: GameEventKind::MetaDePatrocinio { clube, cota, bonus },
                });
            }
        }
        if !mensal {
            return out;
        }
        // os níveis só servem às cotas vagas (a maioria dos clubes não tem)
        let vaga = |c: &Cota| p.contrato(*c).is_none() && p.oferta(*c).is_none();
        let niveis = if Cota::ALL.iter().any(vaga) {
            niveis(world, &ids, clube)
        } else {
            Niveis::default()
        };
        let d = financas::divisao(world, clube);
        for c in &p.contratos {
            let cota = c.termos.cota;
            if d > c.termos.divisao {
                // rebaixado: a marca sai sem multa
                out.push(cmd(
                    clube,
                    AcaoPatrocinio::Encerrar {
                        cota,
                        multa: Money::ZERO,
                    },
                ));
                out.push(Command::Emit {
                    priority: prioridade,
                    kind: GameEventKind::PatrocinioEncerrado { clube, cota },
                });
            } else {
                out.push(cmd(clube, AcaoPatrocinio::Pagar(cota)));
            }
        }
        for cota in Cota::ALL.into_iter().filter(vaga) {
            let leva = ofertas_em(world, &niveis, seed, clube, cota);
            // a líder vem primeiro: é a melhor da leva
            let Some(&lider) = leva.first() else {
                continue;
            };
            if usuario == Some(clube) {
                let Ok(prazo) = world.data.add_days(i32::from(r.prazo_dias)) else {
                    continue;
                };
                for &t in &leva {
                    out.push(cmd(
                        clube,
                        AcaoPatrocinio::Ofertar(Oferta { termos: t, prazo }),
                    ));
                }
                out.push(Command::Emit {
                    priority: crate::EventPriority::Interrompe,
                    kind: GameEventKind::PropostaPatrocinio {
                        clube,
                        cota,
                        mensal: lider.mensal,
                    },
                });
            } else {
                // a IA escolhe a melhor oferta da leva
                out.push(cmd(clube, AcaoPatrocinio::Assinar(lider)));
            }
        }
        out
    });
    out.extend(por_clube.into_iter().flatten());
}

/// A resposta do usuário à oferta da `marca` na cota; sem a oferta (a marca
/// a retirou ou outra resposta do dia fechou a cota), nada.
#[expect(
    clippy::too_many_arguments,
    reason = "o pedido desmontado, sem struct só para isto"
)]
fn responder(
    world: &World,
    seed: u64,
    r: &RegrasPatrocinio,
    clube: ClubId,
    cota: Cota,
    marca: u16,
    resposta: RespostaPatrocinio,
    out: &mut Vec<Command>,
) {
    let Some(o) = do_clube(world, clube).oferta_da_marca(cota, marca).copied() else {
        return;
    };
    let t = o.termos;
    match resposta {
        RespostaPatrocinio::Aceitar => out.push(cmd(clube, AcaoPatrocinio::Assinar(t))),
        RespostaPatrocinio::Recusar => {
            out.push(cmd(clube, AcaoPatrocinio::Recusar { cota, marca }));
        }
        RespostaPatrocinio::Negociar { mensal, meses } => {
            let mut rng = SeedTree::stream(
                seed,
                SystemTag::Financas,
                PROPOSITO_NEGOCIACAO,
                world.data,
                clube.0,
                None,
            );
            let margem = i64::from(rng.below(u32::from(r.margem_bps) + 1).unwrap_or(0));
            // contrato mais longo vale um pouco mais para a marca
            let teto = t.mensal.0 * (10_000 + margem) / 10_000;
            if mensal.0 <= teto {
                let novo = com_valores(r, cota, t.marca, mensal, meses, t.divisao, t.metas);
                out.push(cmd(clube, AcaoPatrocinio::Assinar(novo)));
            } else {
                out.push(cmd(clube, AcaoPatrocinio::RetirarOferta { cota, marca }));
            }
        }
    }
}

/// A única escrita em `gestao.patrocinios` (e o caixa que o acompanha).
pub(crate) fn aplicar(
    world: &mut World,
    clube: ClubId,
    acao: AcaoPatrocinio,
) -> Result<(), CoreError> {
    let temporada = world.season;
    let mut p = do_clube(world, clube);
    let mut caixa = Money::ZERO;
    match acao {
        AcaoPatrocinio::Ofertar(o) => {
            let (cota, marca) = (o.termos.cota, o.termos.marca);
            p.ofertas
                .retain(|x| (x.termos.cota, x.termos.marca) != (cota, marca));
            p.ofertas.push(o);
        }
        AcaoPatrocinio::RetirarOferta { cota, marca } => {
            p.ofertas
                .retain(|x| (x.termos.cota, x.termos.marca) != (cota, marca));
        }
        AcaoPatrocinio::Recusar { cota, marca } => {
            p.ofertas
                .retain(|x| (x.termos.cota, x.termos.marca) != (cota, marca));
            // as recusas de temporadas passadas já não valem
            p.recusadas.retain(|r| r.temporada == temporada);
            p.recusadas.push(Recusa {
                cota,
                marca,
                temporada,
            });
        }
        AcaoPatrocinio::Assinar(t) => {
            // assinar fecha a cota: as outras ofertas dela saem
            p.ofertas.retain(|x| x.termos.cota != t.cota);
            if p.contrato(t.cota).is_none() {
                p.contratos.push(Contrato {
                    termos: t,
                    meses_restantes: t.meses,
                    temporada,
                    pago: Money::ZERO,
                });
            }
        }
        AcaoPatrocinio::Pagar(cota) => {
            if let Some(c) = p.contratos.iter_mut().find(|c| c.termos.cota == cota) {
                caixa = c.termos.mensal;
                c.pago = c.pago.saturating_add(caixa);
                c.meses_restantes = c.meses_restantes.saturating_sub(1);
            }
            p.contratos.retain(|c| c.meses_restantes > 0);
        }
        AcaoPatrocinio::Meta { cota, bonus } => {
            if let Some(c) = p.contratos.iter_mut().find(|c| c.termos.cota == cota) {
                caixa = bonus;
                c.pago = c.pago.saturating_add(bonus);
                c.temporada = temporada;
            }
        }
        AcaoPatrocinio::Encerrar { cota, multa } => {
            if p.contrato(cota).is_some() {
                caixa = Money(-multa.0);
            }
            p.contratos.retain(|x| x.termos.cota != cota);
        }
    }
    if caixa != Money::ZERO {
        financas::de(world, clube)?.lancar(financas::Categoria::Patrocinio, caixa)?;
    }
    world.gestao.patrocinios.insert(clube, p);
    Ok(())
}

#[cfg(test)]
#[path = "patrocinio_tests.rs"]
mod tests;

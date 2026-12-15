//! Premios (Story 14.3, FR-34): tecnico do mes no `MonthStart`; na `Virada`,
//! tecnico do ano e revelacao, Melhor Clube e Melhor Pais, o melhor de cada
//! posicao, a Bola de Ouro e o premio ao clube pelo artilheiro de cada
//! competicao. Tudo fica para sempre em [`Premiacoes`]; o titulo de Craque
//! tambem. Puro e inteiro; so `apply` grava.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uaifoot_rules::{Familiarity, Position};

use super::experiencia::{Campanha, campanhas};
use crate::{
    ClubId, CoachId, Command, CompetitionId, Date, NationId, PlayerId, SeasonSummary, World,
    forca_efetiva_posicao,
};

/// O premio. O `postcard` grava o indice da variante: so acrescente no fim.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum TipoPremio {
    TecnicoDoMes,
    TecnicoDoAno,
    TecnicoRevelacao,
    MelhorClube,
    MelhorPais,
    /// Melhor jogador da posicao natural.
    MelhorDaPosicao(Position),
    BolaDeOuro,
    /// Ao clube do artilheiro da competicao.
    Artilheiro(CompetitionId),
}

/// Quem ganhou (ou o vinculo de quem ganhou).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Premiado {
    Tecnico(CoachId),
    Clube(ClubId),
    Pais(NationId),
    Jogador(PlayerId),
}

/// Um premio concedido.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Premio {
    /// O ano da conquista.
    pub temporada: u16,
    /// `1..=12` no tecnico do mes; `0` nos anuais.
    pub mes: u8,
    pub tipo: TipoPremio,
    pub vencedor: Premiado,
    /// O clube do tecnico ou do jogador; no premio de artilharia, o jogador.
    pub vinculo: Option<Premiado>,
    /// A metrica que decidiu: pontos, media em centesimos ou gols.
    pub metrica: i64,
}

/// O historico permanente de premios e os Craques. Nunca e podado.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Premiacoes {
    /// Em ordem de concessao.
    pub historico: Vec<Premio>,
    /// Atletas com o titulo permanente de Craque, em ordem de ID.
    pub craques: Vec<PlayerId>,
}

impl Premiacoes {
    /// Os premios de um ano.
    pub fn do_ano(&self, temporada: u16) -> impl Iterator<Item = &Premio> {
        self.historico
            .iter()
            .filter(move |p| p.temporada == temporada)
    }

    /// Os premios de uma entidade, como vencedor ou vinculo.
    pub fn de(&self, quem: Premiado) -> impl Iterator<Item = &Premio> {
        self.historico
            .iter()
            .filter(move |p| p.vencedor == quem || p.vinculo == Some(quem))
    }
}

fn pontos(c: &Campanha) -> i64 {
    i64::from(c.vitorias) * 3 + i64::from(c.empates)
}

/// O clube atual de um tecnico: o do primeiro contrato vigente.
fn clube_do_tecnico(world: &World, coach: CoachId) -> Option<Premiado> {
    world
        .contratos
        .iter()
        .find(|(_, k)| k.coach_id == coach && k.ativo(world.data))
        .and_then(|(_, k)| super::experiencia::clube_do_vinculo(world, k.employer))
        .map(Premiado::Clube)
}

/// O tecnico do mes que acabou: mais pontos, depois mais vitorias e menor ID.
/// No dia 1; sem jogo no mes, nao ha premio.
pub fn tecnico_do_mes(world: &World) -> Vec<Command> {
    if world.data.day() != 1 || world.data == world.data_inicial {
        return Vec::new();
    }
    let (ano, mes) = match world.data.month() {
        1 => (world.data.year() - 1, 12),
        m => (world.data.year(), m - 1),
    };
    let Ok(inicio) = Date::new(ano, mes, 1) else {
        return Vec::new();
    };
    let hoje = world.data;
    let todas = campanhas(world, |d| inicio <= d && d < hoje);
    let Some((&coach, c)) = todas
        .iter()
        .filter(|(_, c)| c.jogos > 0)
        .max_by_key(|(id, c)| (pontos(c), c.vitorias, Reverse(**id)))
    else {
        return Vec::new();
    };
    vec![Command::RegistrarPremio(Premio {
        // o ano do mes premiado; dezembro conta na temporada que acabou
        temporada: u16::try_from(ano).unwrap_or(world.season),
        mes,
        tipo: TipoPremio::TecnicoDoMes,
        vencedor: Premiado::Tecnico(coach),
        vinculo: clube_do_tecnico(world, coach),
        metrica: pontos(c),
    })]
}

/// Ordem dos jogadores: media, jogos avaliados, forca e, por fim, menor ID.
type Chave = (u16, u16, u16, Reverse<PlayerId>);

/// A posicao natural do atleta: a primeira [`Familiarity::Natural`].
fn posicao_natural(p: &crate::Player) -> Option<Position> {
    p.posicoes
        .iter()
        .find(|&(_, &f)| f == Familiarity::Natural)
        .map(|(&pos, _)| pos)
}

/// Os premios anuais e os novos Craques da temporada `resumo`, cujos titulos
/// por tecnico vem em `titulos`.
pub fn premios_anuais(
    world: &World,
    resumo: &SeasonSummary,
    titulos: &BTreeMap<CoachId, u16>,
) -> Vec<Command> {
    let Ok(regras) = world.regras_carreira() else {
        return Vec::new();
    };
    let r = &regras.premios;
    let temporada = resumo.year;
    let titulo = i64::from(r.titulo_pontos);
    let mut out = Vec::new();
    let mut premio = |tipo, vencedor, vinculo, metrica| {
        out.push(Command::RegistrarPremio(Premio {
            temporada,
            mes: 0,
            tipo,
            vencedor,
            vinculo,
            metrica,
        }));
    };

    // tecnicos: pontos de jogo e titulos da temporada
    let todas = campanhas(world, |d| d.year() == i32::from(temporada));
    let nota = |coach: &CoachId, c: &Campanha| {
        pontos(c) + titulo * i64::from(titulos.get(coach).copied().unwrap_or(0))
    };
    let mut tecnicos: Vec<(i64, u16, Reverse<CoachId>)> = todas
        .iter()
        .filter(|(_, c)| c.jogos > 0)
        .map(|(id, c)| (nota(id, c), c.aproveitamento_bps(), Reverse(*id)))
        .collect();
    tecnicos.sort_unstable_by(|a, b| b.cmp(a));
    if let Some(&(n, _, Reverse(coach))) = tecnicos.first() {
        premio(
            TipoPremio::TecnicoDoAno,
            Premiado::Tecnico(coach),
            clube_do_tecnico(world, coach),
            n,
        );
    }
    let revelacao = tecnicos.iter().skip(1).find(|(_, _, Reverse(id))| {
        world
            .tecnicos
            .get(*id)
            .is_ok_and(|t| t.ranking.historico.len() <= usize::from(r.revelacao_max_temporadas))
    });
    if let Some(&(n, _, Reverse(coach))) = revelacao {
        premio(
            TipoPremio::TecnicoRevelacao,
            Premiado::Tecnico(coach),
            clube_do_tecnico(world, coach),
            n,
        );
    }

    // clubes e selecoes: pontos de jogo e titulos de todas as competicoes
    let mut times: BTreeMap<ClubId, i64> = BTreeMap::new();
    for c in resumo.competitions.values() {
        for (&k, s) in &c.clubes {
            *times.entry(k).or_default() += i64::from(s.vitorias) * 3 + i64::from(s.empates);
        }
        if let Some(k) = c.campeao {
            *times.entry(k).or_default() += titulo;
        }
    }
    let melhor = |selecao: bool| {
        times
            .iter()
            .filter_map(|(&k, &n)| {
                let s = world.clubes.get(k).ok()?.selecao;
                (s.is_some() == selecao).then_some((n, Reverse(k), s))
            })
            .max()
    };
    if let Some((n, Reverse(k), _)) = melhor(false) {
        premio(TipoPremio::MelhorClube, Premiado::Clube(k), None, n);
    }
    if let Some((n, Reverse(k), Some(nacao))) = melhor(true) {
        let vinculo = Some(Premiado::Clube(k));
        premio(TipoPremio::MelhorPais, Premiado::Pais(nacao), vinculo, n);
    }

    // jogadores: media, jogos avaliados e forca na posicao natural
    let elencos: BTreeMap<PlayerId, ClubId> = world
        .clubes
        .iter()
        .filter(|(_, c)| c.selecao.is_none())
        .flat_map(|(id, c)| {
            c.profissionais
                .iter()
                .chain(&c.juniores)
                .map(move |&j| (j, id))
        })
        .collect();
    let mut candidatos: Vec<(Chave, Position)> = world
        .jogadores
        .iter()
        .filter(|(_, p)| !p.aposentado)
        .filter_map(|(id, p)| {
            let media = p.notas_temporada.media_centesimos(r.jogador_min_jogos)?;
            let pos = posicao_natural(p)?;
            let forca = forca_efetiva_posicao(p, pos, &world.regras_jogadores);
            let jogos = p.notas_temporada.jogos_avaliados;
            Some(((media, jogos, forca, Reverse(id)), pos))
        })
        .collect();
    candidatos.sort_unstable_by_key(|a| Reverse(a.0));
    let vinculo = |j: PlayerId| elencos.get(&j).map(|&k| Premiado::Clube(k));
    let mut premiados = Vec::new();
    if let Some(&((media, _, _, Reverse(j)), _)) = candidatos.first() {
        premio(
            TipoPremio::BolaDeOuro,
            Premiado::Jogador(j),
            vinculo(j),
            i64::from(media),
        );
        premiados.push(j);
    }
    for pos in Position::ALL {
        if let Some(&((media, _, _, Reverse(j)), _)) = candidatos.iter().find(|(_, p)| *p == pos) {
            premio(
                TipoPremio::MelhorDaPosicao(pos),
                Premiado::Jogador(j),
                vinculo(j),
                i64::from(media),
            );
            premiados.push(j);
        }
    }

    // o clube do artilheiro de cada competicao
    for (&comp, c) in &resumo.competitions {
        if let Some(a) = c.artilharia.first().filter(|a| a.gols > 0) {
            premio(
                TipoPremio::Artilheiro(comp),
                Premiado::Clube(a.clube),
                Some(Premiado::Jogador(a.jogador)),
                i64::from(a.gols),
            );
        }
    }

    // o titulo permanente de Craque
    for (id, p) in world.jogadores.iter() {
        if p.aposentado || world.premiacoes.craques.binary_search(&id).is_ok() {
            continue;
        }
        let forte = posicao_natural(p).is_some_and(|pos| {
            forca_efetiva_posicao(p, pos, &world.regras_jogadores) >= r.craque_forca_bps
        });
        let media = p
            .notas_temporada
            .media_centesimos(r.craque_min_jogos)
            .is_some_and(|m| m >= r.craque_media);
        if forte || media || premiados.contains(&id) {
            out.push(Command::ConcederCraque { jogador: id });
        }
    }
    out
}

#[cfg(test)]
#[path = "premios_tests.rs"]
mod tests;

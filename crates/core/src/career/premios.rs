//! Premios (Story 14.3, FR-34): tecnico do mes no `MonthStart`; na `Virada`,
//! tecnico do ano e revelacao, Melhor Clube e Melhor Pais, o melhor de cada
//! posicao, a Bola de Ouro e o premio ao clube pelo artilheiro de cada
//! competicao. Tudo fica para sempre em [`Premiacoes`]; o titulo de Craque
//! tambem. Puro e inteiro; so `apply` grava.
//!
//! Itens 15 a 17 da 4.3 (17/12/2026): os titulos de cada jogador do elenco
//! campeao ([`TituloJogador`]), o craque de cada campeonato (soma dos
//! melhores em campo e das notas) e a selecao do ano (11 numa formacao
//! fechada, [`FORMACAO_SELECAO`]), a geral e uma por campeonato.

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
    /// Item 16 da 4.3: o melhor jogador da competicao.
    CraqueDoCampeonato(CompetitionId),
    /// Item 17 da 4.3: uma vaga (`0..11`, indice de [`FORMACAO_SELECAO`]) da
    /// selecao do ano; `competicao` `None` e a geral.
    SelecaoDoAno {
        competicao: Option<CompetitionId>,
        vaga: u8,
    },
}

impl TipoPremio {
    /// A competicao do premio, nos que tem uma (artilheiro, craque e selecao
    /// do campeonato).
    pub fn competicao(self) -> Option<CompetitionId> {
        match self {
            Self::Artilheiro(c) | Self::CraqueDoCampeonato(c) => Some(c),
            Self::SelecaoDoAno { competicao, .. } => competicao,
            _ => None,
        }
    }
}

/// Item 17 da 4.3: a formacao fechada da selecao do ano, um 4-3-3 (goleiro,
/// laterais, dois zagueiros, volante, meia central, meia, pontas e
/// centroavante). A vaga `i` vai ao melhor da posicao natural ainda livre.
pub const FORMACAO_SELECAO: [Position; 11] = [
    Position::Gol,
    Position::Ld,
    Position::Zag,
    Position::Zag,
    Position::Le,
    Position::Vol,
    Position::Mc,
    Position::Mei,
    Position::Pd,
    Position::Ca,
    Position::Pe,
];

/// Item 16: jogos minimos numa competicao para concorrer ao craque e a
/// selecao dela. Tres tira quem jogou so a primeira fase de uma copa.
pub const MIN_JOGOS_COMPETICAO: u16 = 3;

/// Item 16: quanto vale cada melhor em campo no placar do craque, em meias
/// estrelas (dez = uma nota 5,0 a mais).
pub const PESO_CRAQUE_DO_JOGO: u32 = 10;

/// Item 15 da 4.3: um titulo no historico de um jogador.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct TituloJogador {
    pub temporada: u16,
    pub competicao: CompetitionId,
    /// O clube pelo qual ganhou.
    pub clube: ClubId,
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
    /// Item 15 da 4.3: os titulos de cada jogador, em ordem de
    /// `(temporada, competicao)`. Nunca e podado.
    #[serde(default)]
    pub titulos_jogadores: BTreeMap<PlayerId, Vec<TituloJogador>>,
}

impl Premiacoes {
    /// Os premios de um ano.
    pub fn do_ano(&self, temporada: u16) -> impl Iterator<Item = &Premio> {
        self.historico
            .iter()
            .filter(move |p| p.temporada == temporada)
    }

    /// Item 15: os titulos do jogador, do mais antigo.
    pub fn titulos_do_jogador(&self, jogador: PlayerId) -> &[TituloJogador] {
        self.titulos_jogadores
            .get(&jogador)
            .map_or(&[], Vec::as_slice)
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

/// Item 15: o titulo de `competicao` no historico de cada profissional do
/// elenco do `campeao` (o elenco do dia do encerramento).
pub fn comandos_titulo_jogadores(
    world: &World,
    temporada: u16,
    competicao: CompetitionId,
    campeao: ClubId,
) -> Option<Command> {
    let elenco = &world.clubes.get(campeao).ok()?.profissionais;
    (!elenco.is_empty()).then(|| {
        Command::Carreira(super::painel::ComandoCarreira::RegistrarTituloJogadores {
            titulo: TituloJogador {
                temporada,
                competicao,
                clube: campeao,
            },
            jogadores: elenco.clone(),
        })
    })
}

/// Item 16: o que um jogador fez numa competicao: jogos com nota, soma das
/// meias estrelas e vezes melhor em campo.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct NaCompeticao {
    pub jogos: u16,
    pub soma_meias: u32,
    pub craques: u16,
}

impl NaCompeticao {
    /// O placar do craque do campeonato: soma das notas mais
    /// [`PESO_CRAQUE_DO_JOGO`] por melhor em campo.
    pub fn placar(&self) -> u32 {
        self.soma_meias + PESO_CRAQUE_DO_JOGO * u32::from(self.craques)
    }

    /// A media em centesimos (`800` = 8,00).
    pub fn media_centesimos(&self) -> u16 {
        let j = u32::from(self.jogos.max(1));
        u16::try_from((self.soma_meias * 50 + j / 2) / j).unwrap_or(u16::MAX)
    }
}

/// Item 16: a campanha de cada jogador em cada competicao da `temporada`,
/// pelas notas das partidas ainda no mundo.
pub fn por_competicao(
    world: &World,
    temporada: u16,
) -> BTreeMap<CompetitionId, BTreeMap<PlayerId, NaCompeticao>> {
    let mut out: BTreeMap<CompetitionId, BTreeMap<PlayerId, NaCompeticao>> = BTreeMap::new();
    for (_, f) in world.partidas.iter() {
        let Some(fase) = f.fase.filter(|_| f.resultado.is_some()) else {
            continue;
        };
        let da_temporada = world
            .competicoes
            .get(fase.competicao)
            .is_ok_and(|c| crate::competitions::temporada_em(&c.def, f.data) == temporada);
        if !da_temporada {
            continue;
        }
        let comp = out.entry(fase.competicao).or_default();
        for n in &f.notas {
            let Some(meias) = n.half_stars else { continue };
            let e = comp.entry(n.player_id).or_default();
            e.jogos = e.jogos.saturating_add(1);
            e.soma_meias = e.soma_meias.saturating_add(u32::from(meias));
            e.craques = e.craques.saturating_add(u16::from(n.is_man_of_the_match));
        }
    }
    out
}

/// Item 17: a selecao numa [`FORMACAO_SELECAO`] a partir dos candidatos ja
/// ordenados do melhor para o pior, cada um com a posicao natural. Vaga sem
/// candidato fica vazia. Devolve `(vaga, jogador, metrica)`.
fn montar_selecao(candidatos: &[(PlayerId, Position, i64)]) -> Vec<(u8, PlayerId, i64)> {
    let mut usados = Vec::new();
    let mut out = Vec::new();
    for (vaga, pos) in (0u8..).zip(FORMACAO_SELECAO) {
        if let Some(&(j, _, m)) = candidatos
            .iter()
            .find(|(j, p, _)| *p == pos && !usados.contains(j))
        {
            usados.push(j);
            out.push((vaga, j, m));
        }
    }
    out
}

/// Itens 16 e 17: o craque e a selecao de cada competicao da `temporada`,
/// sem aviso no feed (sao dezenas por ano). `elencos` da o clube de cada
/// atleta para o vinculo.
fn premios_por_competicao(
    world: &World,
    temporada: u16,
    elencos: &BTreeMap<PlayerId, ClubId>,
) -> Vec<Premio> {
    let vinculo = |j: PlayerId| elencos.get(&j).map(|&k| Premiado::Clube(k));
    let mut out = Vec::new();
    for (comp, jogadores) in por_competicao(world, temporada) {
        let aptos: Vec<(&PlayerId, &NaCompeticao)> = jogadores
            .iter()
            .filter(|(_, e)| e.jogos >= MIN_JOGOS_COMPETICAO)
            .collect();
        let craque = aptos
            .iter()
            .max_by_key(|(id, e)| (e.placar(), e.media_centesimos(), Reverse(**id)));
        if let Some(&(&j, e)) = craque {
            out.push(Premio {
                temporada,
                mes: 0,
                tipo: TipoPremio::CraqueDoCampeonato(comp),
                vencedor: Premiado::Jogador(j),
                vinculo: vinculo(j),
                metrica: i64::from(e.placar()),
            });
        }
        let mut candidatos: Vec<(PlayerId, Position, i64, u16)> = aptos
            .iter()
            .filter_map(|&(&j, e)| {
                let pos = posicao_natural(world.jogadores.get(j).ok()?)?;
                Some((j, pos, i64::from(e.media_centesimos()), e.jogos))
            })
            .collect();
        candidatos.sort_unstable_by_key(|&(j, _, m, jogos)| (Reverse(m), Reverse(jogos), j));
        let candidatos: Vec<_> = candidatos.iter().map(|&(j, p, m, _)| (j, p, m)).collect();
        for (vaga, j, m) in montar_selecao(&candidatos) {
            out.push(Premio {
                temporada,
                mes: 0,
                tipo: TipoPremio::SelecaoDoAno {
                    competicao: Some(comp),
                    vaga,
                },
                vencedor: Premiado::Jogador(j),
                vinculo: vinculo(j),
                metrica: m,
            });
        }
    }
    out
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

    // item 17: a selecao do ano geral, pela mesma ordem da Bola de Ouro
    let geral: Vec<(PlayerId, Position, i64)> = candidatos
        .iter()
        .map(|&((media, _, _, Reverse(j)), pos)| (j, pos, i64::from(media)))
        .collect();
    let mut sem_aviso: Vec<Premio> = montar_selecao(&geral)
        .into_iter()
        .map(|(vaga, j, m)| Premio {
            temporada,
            mes: 0,
            tipo: TipoPremio::SelecaoDoAno {
                competicao: None,
                vaga,
            },
            vencedor: Premiado::Jogador(j),
            vinculo: vinculo(j),
            metrica: m,
        })
        .collect();
    // itens 16 e 17: o craque e a selecao de cada competicao
    sem_aviso.extend(premios_por_competicao(world, temporada, &elencos));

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

    if !sem_aviso.is_empty() {
        out.push(Command::Carreira(
            super::painel::ComandoCarreira::RegistrarPremios(sem_aviso),
        ));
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

//! Motor puro de pontos corridos: pareamento, pontuacao, desempates e
//! artilharia. Tudo dirigido por [`LeagueDef`]; nada nominal de campeonato.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use uaifoot_rules::{LeagueDef, Tiebreaker, Turnos};

use crate::{
    Atuacao, ClubId, Command, CompetitionId, CoreError, Date, Fixture, MatchResult, NewEntity,
    PlayerId, Rng, Sampling, SeedTree, SystemTag, TipoPartida, TmpRef,
};

/// `proposito` do sorteio de mandos.
pub(super) const PROP_MANDOS: u32 = 1;
/// `proposito` do sorteio de desempate.
const PROP_DESEMPATE: u32 = 2;

/// Uma fase de uma competicao.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct FaseId {
    pub competicao: CompetitionId,
    /// Posicao em `CompetitionDef::fases`.
    pub fase: u16,
}

/// Uma fase de liga aberta no mundo.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Liga {
    /// Ano da temporada; tambem a ancora do sorteio de desempate.
    pub temporada: u16,
    pub clubes: Vec<ClubId>,
    pub registro: LeagueRecord,
    /// Os grupos de uma fase de grupos; vazio numa liga.
    pub grupos: Vec<Vec<ClubId>>,
    /// A campanha trazida das fases de origem, quando a fase nao zera pontos.
    pub herdado: Vec<Linha>,
}

/// Uma rodada: todos os jogos na mesma data. `(mandante, visitante)`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rodada {
    pub data: Date,
    pub jogos: Vec<(ClubId, ClubId)>,
}

pub(super) fn invalida<T>(motivo: &'static str) -> Result<T, CoreError> {
    Err(CoreError::InvalidCompetition { motivo })
}

fn check_def(def: &LeagueDef) -> Result<(), CoreError> {
    def.validate()
        .map_err(|motivo| CoreError::InvalidCompetition { motivo })
}

/// Os clubes em ordem de [`ClubId`], exigindo exatamente os `def.clubes()`
/// distintos. A coerencia da definicao e de quem abre a fase.
pub(crate) fn check_clubes(
    def: &LeagueDef,
    clubes: &[ClubId],
) -> Result<BTreeSet<ClubId>, CoreError> {
    let ordenados: BTreeSet<ClubId> = clubes.iter().copied().collect();
    if ordenados.len() != clubes.len() {
        return invalida("clube repetido");
    }
    if ordenados.len() != usize::from(def.clubes()) {
        return invalida("numero de clubes difere das vagas da entrada");
    }
    Ok(ordenados)
}

/// Gera as rodadas (metodo do circulo, mandos de Berger) sobre os clubes em
/// ordem de [`ClubId`]. No turno, mandos e visitas de cada clube diferem em no
/// maximo 1 e se alternam; o `SeedTree` sorteia o giro dos clubes no circulo e a
/// inversao dos mandos. O returno repete o turno com os mandos invertidos.
/// `datas` traz uma data por rodada, crescente.
pub fn gerar_rodadas(
    def: &LeagueDef,
    clubes: &[ClubId],
    datas: &[Date],
    seed: u64,
    fase: FaseId,
) -> Result<Vec<Rodada>, CoreError> {
    rodadas_com(def, clubes, datas, seed, fase, PROP_MANDOS)
}

/// [`gerar_rodadas`] com o `proposito` do sorteio: cada grupo tem o seu.
pub(super) fn rodadas_com(
    def: &LeagueDef,
    clubes: &[ClubId],
    datas: &[Date],
    seed: u64,
    fase: FaseId,
    proposito: u32,
) -> Result<Vec<Rodada>, CoreError> {
    check_def(def)?;
    let ordenados: Vec<ClubId> = check_clubes(def, clubes)?.into_iter().collect();
    if datas.len() != def.rodadas() || !datas.is_sorted_by(|a, b| a < b) {
        return invalida("datas insuficientes ou fora de ordem");
    }
    let Some(&primeira) = datas.first() else {
        return invalida("sem datas");
    };
    let n = ordenados.len();
    let mut rng = SeedTree::stream(
        seed,
        SystemTag::Sorteio,
        proposito,
        primeira,
        fase.competicao.0,
        Some(fase.fase),
    );
    let giro = rng.below(u32::from(def.clubes()))? as usize;
    let inverte = rng.below(2)? == 1;
    // tabela de Berger: `m` rodadas, o indice `m` fixo e os demais no circulo;
    // com `n` impar o fixo e a folga
    let m = n + n % 2 - 1;
    // a posicao `p` do circulo e o clube `(p + giro) % n`; a folga nao tem clube
    let clube = |p: usize| {
        let i = if p < n { (p + giro) % n } else { p };
        ordenados.get(i).copied()
    };
    let mut turno: Vec<Vec<(ClubId, ClubId)>> = (0..m)
        .map(|r| {
            (0..=m / 2)
                .filter_map(|k| {
                    // o mando alterna com a distancia `k` e, no fixo, com a rodada
                    let (a, b, a_manda) = if k == 0 {
                        (r, m, r.is_multiple_of(2))
                    } else {
                        ((r + k) % m, (r + m - k) % m, !k.is_multiple_of(2))
                    };
                    let (ca, cb) = (clube(a)?, clube(b)?);
                    Some(if a_manda != inverte {
                        (ca, cb)
                    } else {
                        (cb, ca)
                    })
                })
                .collect()
        })
        .collect();
    if def.turnos == Turnos::TurnoEReturno {
        let returno: Vec<_> = turno
            .iter()
            .map(|jogos| jogos.iter().map(|&(m, v)| (v, m)).collect())
            .collect();
        turno.extend(returno);
    }
    Ok(datas
        .iter()
        .zip(turno)
        .map(|(&data, jogos)| Rodada { data, jogos })
        .collect())
}

/// O `TmpRef` do jogo `chave` da fase: 12 bits de competicao, 4 de fase e 16 de
/// chave.
pub(super) fn tmp_ref(fase: FaseId, chave: usize) -> Result<TmpRef, CoreError> {
    let competicao = fase.competicao.0;
    match u16::try_from(chave) {
        Ok(chave) if competicao < 1 << 12 && fase.fase < 1 << 4 => Ok(TmpRef(
            competicao << 20 | u32::from(fase.fase) << 16 | u32::from(chave),
        )),
        _ => invalida("(competicao, fase, chave) nao cabe no TmpRef"),
    }
}

/// `Create` de cada `Fixture`, em ordem `(rodada, jogo)`. O `TmpRef` vem de
/// `(competicao, fase, chave)`, e o `MatchId` nasce no mesmo comando.
pub fn comandos_de_calendario(
    rodadas: &[Rodada],
    regras: &str,
    fase: FaseId,
) -> Result<Vec<Command>, CoreError> {
    rodadas
        .iter()
        .flat_map(|r| r.jogos.iter().map(|&jogo| (r.data, jogo)))
        .enumerate()
        .map(|(chave, (data, (mandante, visitante)))| {
            Ok(Command::Create {
                tmp: tmp_ref(fase, chave)?,
                entity: NewEntity::Fixture(Fixture {
                    data,
                    mandante,
                    visitante,
                    tipo: TipoPartida::Liga,
                    regras: regras.to_owned(),
                    fase: Some(fase),
                    resultado: None,
                    notas: Vec::new(),
                    publico: 0,
                }),
            })
        })
        .collect()
}

/// Um jogo apurado da fase, com disciplina.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PartidaLiga {
    pub mandante: ClubId,
    pub visitante: ClubId,
    pub gols_mandante: u8,
    pub gols_visitante: u8,
    /// `[mandante, visitante]`.
    pub vermelhos: [u16; 2],
    pub amarelos: [u16; 2],
}

/// Jogos apurados e gols por jogador de uma fase, acumulados a cada rodada.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct LeagueRecord {
    pub partidas: Vec<PartidaLiga>,
    /// Jogador -> (clube, gols).
    pub gols: BTreeMap<PlayerId, (ClubId, u32)>,
}

impl LeagueRecord {
    /// Registra um jogo `(mandante, visitante)` encerrado, a partir do placar e
    /// da sumula. Em caso de erro nada muda.
    pub fn registrar(
        &mut self,
        def: &LeagueDef,
        clubes: &[ClubId],
        (mandante, visitante): (ClubId, ClubId),
        resultado: &MatchResult,
        atuacoes: &[Atuacao],
    ) -> Result<(), CoreError> {
        let lista = check_clubes(def, clubes)?;
        if mandante == visitante {
            return invalida(crate::error::CONTRA_SI_MESMO);
        }
        if !lista.contains(&mandante) || !lista.contains(&visitante) {
            return invalida("partida com clube fora da fase");
        }
        let mut jogo = Self::default();
        let mut partida = PartidaLiga {
            mandante,
            visitante,
            gols_mandante: resultado.gols_mandante,
            gols_visitante: resultado.gols_visitante,
            vermelhos: [0; 2],
            amarelos: [0; 2],
        };
        for a in atuacoes {
            if a.clube != mandante && a.clube != visitante {
                return invalida("atuacao de clube fora da partida");
            }
            let lado = usize::from(a.clube == visitante);
            if let Some(v) = partida.vermelhos.get_mut(lado) {
                *v = v.saturating_add(u16::from(a.vermelho));
            }
            if let Some(y) = partida.amarelos.get_mut(lado) {
                *y = y.saturating_add(u16::from(a.amarelos));
            }
            if a.gols > 0 {
                jogo.gols.insert(a.jogador, (a.clube, u32::from(a.gols)));
            }
        }
        jogo.partidas.push(partida);
        self.somar(jogo)
    }

    /// Acrescenta os jogos e gols de `outro`; um mando ja registrado e erro.
    pub(crate) fn somar(&mut self, outro: Self) -> Result<(), CoreError> {
        let repetida = outro.partidas.iter().any(|n| {
            self.partidas
                .iter()
                .any(|p| (p.mandante, p.visitante) == (n.mandante, n.visitante))
        });
        if repetida {
            return invalida("partida ja registrada");
        }
        self.partidas.extend(outro.partidas);
        for (jogador, (clube, gols)) in outro.gols {
            let total = &mut self.gols.entry(jogador).or_insert((clube, 0)).1;
            *total = total.saturating_add(gols);
        }
        Ok(())
    }
}

/// Linha da tabela.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Linha {
    pub clube: ClubId,
    /// 1-based.
    pub posicao: u16,
    pub jogos: u16,
    pub vitorias: u16,
    pub empates: u16,
    pub derrotas: u16,
    pub gols_pro: u32,
    pub gols_contra: u32,
    pub pontos: u32,
    pub vermelhos: u32,
    pub amarelos: u32,
}

impl Linha {
    fn nova(clube: ClubId) -> Self {
        Self {
            clube,
            posicao: 0,
            jogos: 0,
            vitorias: 0,
            empates: 0,
            derrotas: 0,
            gols_pro: 0,
            gols_contra: 0,
            pontos: 0,
            vermelhos: 0,
            amarelos: 0,
        }
    }

    fn somar(&mut self, o: &Self) {
        self.jogos = self.jogos.saturating_add(o.jogos);
        self.vitorias = self.vitorias.saturating_add(o.vitorias);
        self.empates = self.empates.saturating_add(o.empates);
        self.derrotas = self.derrotas.saturating_add(o.derrotas);
        self.gols_pro = self.gols_pro.saturating_add(o.gols_pro);
        self.gols_contra = self.gols_contra.saturating_add(o.gols_contra);
        self.pontos = self.pontos.saturating_add(o.pontos);
        self.vermelhos = self.vermelhos.saturating_add(o.vermelhos);
        self.amarelos = self.amarelos.saturating_add(o.amarelos);
    }

    pub fn saldo(&self) -> i64 {
        i64::from(self.gols_pro) - i64::from(self.gols_contra)
    }
}

fn pontuar(def: &LeagueDef, l: &mut Linha, pro: u8, contra: u8, vermelhos: u16, amarelos: u16) {
    l.jogos = l.jogos.saturating_add(1);
    l.gols_pro = l.gols_pro.saturating_add(u32::from(pro));
    l.gols_contra = l.gols_contra.saturating_add(u32::from(contra));
    l.vermelhos = l.vermelhos.saturating_add(u32::from(vermelhos));
    l.amarelos = l.amarelos.saturating_add(u32::from(amarelos));
    let (contador, pontos) = match pro.cmp(&contra) {
        std::cmp::Ordering::Greater => (&mut l.vitorias, def.pontos.vitoria),
        std::cmp::Ordering::Equal => (&mut l.empates, def.pontos.empate),
        std::cmp::Ordering::Less => (&mut l.derrotas, def.pontos.derrota),
    };
    *contador = contador.saturating_add(1);
    l.pontos = l.pontos.saturating_add(u32::from(pontos));
}

/// As linhas de `clubes` considerando so os jogos entre eles.
fn linhas<'a>(
    def: &LeagueDef,
    clubes: impl IntoIterator<Item = &'a ClubId>,
    partidas: &[PartidaLiga],
) -> BTreeMap<ClubId, Linha> {
    let mut t: BTreeMap<ClubId, Linha> = clubes.into_iter().map(|&c| (c, Linha::nova(c))).collect();
    for p in partidas {
        if !t.contains_key(&p.mandante) || !t.contains_key(&p.visitante) {
            continue;
        }
        let ([vm, vv], [am, av]) = (p.vermelhos, p.amarelos);
        let (gm, gv) = (p.gols_mandante, p.gols_visitante);
        if let Some(l) = t.get_mut(&p.mandante) {
            pontuar(def, l, gm, gv, vm, am);
        }
        if let Some(l) = t.get_mut(&p.visitante) {
            pontuar(def, l, gv, gm, vv, av);
        }
    }
    t
}

/// A campanha de `clubes` na fase: a herdada mais a dos jogos registrados.
pub(super) fn campanha(
    def: &LeagueDef,
    clubes: &BTreeSet<ClubId>,
    partidas: &[PartidaLiga],
    herdado: &[Linha],
) -> BTreeMap<ClubId, Linha> {
    let mut t = linhas(def, clubes, partidas);
    for h in herdado {
        if let Some(l) = t.get_mut(&h.clube) {
            l.somar(h);
        }
    }
    t
}

/// O que nao muda durante uma ordenacao.
struct Apuracao<'a> {
    def: &'a LeagueDef,
    tabela: BTreeMap<ClubId, Linha>,
    partidas: &'a [PartidaLiga],
    sorteio: BTreeMap<ClubId, u32>,
}

impl Apuracao<'_> {
    /// As linhas de `clubes` em ordem, com a posicao dentro deles.
    fn tabela_de(&self, mut clubes: Vec<ClubId>) -> Vec<Linha> {
        // a ordem de entrada nao pode decidir nada
        clubes.sort_unstable();
        (1..)
            .zip(self.ordenar(clubes, &self.def.desempates))
            .filter_map(|(posicao, c)| {
                let linha = self.tabela.get(&c)?;
                Some(Linha { posicao, ..*linha })
            })
            .collect()
    }

    /// Ordena um grupo empatado pelo primeiro criterio e desce nos que seguirem
    /// empatados com os criterios restantes.
    fn ordenar(&self, grupo: Vec<ClubId>, criterios: &[Tiebreaker]) -> Vec<ClubId> {
        let Some((&criterio, resto)) = criterios.split_first() else {
            return grupo;
        };
        if grupo.len() <= 1 {
            return grupo;
        }
        // confronto direto: a mini-tabela so dos jogos entre os empatados
        let confronto =
            (criterio == Tiebreaker::HeadToHead).then(|| linhas(self.def, &grupo, self.partidas));
        let mut chaves: Vec<([i64; 3], ClubId)> = grupo
            .into_iter()
            .map(|c| (self.chave(criterio, c, confronto.as_ref()), c))
            .collect();
        // maior chave primeiro; a ordem de `ClubId` fixa o que sobrar
        chaves.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        chaves
            .chunk_by(|a, b| a.0 == b.0)
            .flat_map(|empate| self.ordenar(empate.iter().map(|&(_, c)| c).collect(), resto))
            .collect()
    }

    /// Chave de um criterio: maior e melhor.
    fn chave(
        &self,
        criterio: Tiebreaker,
        clube: ClubId,
        confronto: Option<&BTreeMap<ClubId, Linha>>,
    ) -> [i64; 3] {
        let Some(l) = self.tabela.get(&clube) else {
            return [0; 3];
        };
        let um = |v: i64| [v, 0, 0];
        match criterio {
            Tiebreaker::Points => um(l.pontos.into()),
            Tiebreaker::Wins => um(l.vitorias.into()),
            Tiebreaker::GoalDiff => um(l.saldo()),
            Tiebreaker::GoalsFor => um(l.gols_pro.into()),
            Tiebreaker::FewestRedCards => um(-i64::from(l.vermelhos)),
            Tiebreaker::FewestYellowCards => um(-i64::from(l.amarelos)),
            Tiebreaker::DrawLot => um(self.sorteio.get(&clube).copied().unwrap_or(0).into()),
            Tiebreaker::HeadToHead => confronto
                .and_then(|t| t.get(&clube))
                .map_or([0; 3], |m| [m.pontos.into(), m.saldo(), m.gols_pro.into()]),
        }
    }
}

/// Tabela ordenada pelos desempates do pack. O sorteio e ancorado na
/// `temporada` da fase, nao no dia da consulta.
pub fn classificar(
    def: &LeagueDef,
    clubes: &[ClubId],
    rec: &LeagueRecord,
    seed: u64,
    fase: FaseId,
    temporada: u16,
) -> Result<Vec<Linha>, CoreError> {
    check_def(def)?;
    let apuracao = apurar(def, clubes, rec, &[], seed, fase, temporada)?;
    Ok(apuracao.tabela_de(apuracao.tabela.keys().copied().collect()))
}

/// As tabelas de uma fase aberta, uma por grupo (uma so numa liga), com a
/// campanha herdada.
pub fn classificar_fase(
    def: &LeagueDef,
    liga: &Liga,
    seed: u64,
    fase: FaseId,
) -> Result<Vec<Vec<Linha>>, CoreError> {
    let apuracao = apurar(
        def,
        &liga.clubes,
        &liga.registro,
        &liga.herdado,
        seed,
        fase,
        liga.temporada,
    )?;
    Ok(if liga.grupos.is_empty() {
        vec![apuracao.tabela_de(apuracao.tabela.keys().copied().collect())]
    } else {
        liga.grupos
            .iter()
            .map(|g| apuracao.tabela_de(g.clone()))
            .collect()
    })
}

fn apurar<'a>(
    def: &'a LeagueDef,
    clubes: &[ClubId],
    rec: &'a LeagueRecord,
    herdado: &[Linha],
    seed: u64,
    fase: FaseId,
    temporada: u16,
) -> Result<Apuracao<'a>, CoreError> {
    let ids = check_clubes(def, clubes)?;
    let mut mandos = BTreeSet::new();
    for p in &rec.partidas {
        let (m, v) = (p.mandante, p.visitante);
        if m == v {
            return invalida(crate::error::CONTRA_SI_MESMO);
        }
        if !ids.contains(&m) || !ids.contains(&v) {
            return invalida("partida com clube fora da fase");
        }
        if !mandos.insert((m, v)) {
            return invalida("partida ja registrada");
        }
    }
    let mut rng = SeedTree::stream(
        seed,
        SystemTag::Sorteio,
        PROP_DESEMPATE,
        Date::new(i32::from(temporada), 1, 1)?,
        fase.competicao.0,
        Some(fase.fase),
    );
    Ok(Apuracao {
        def,
        tabela: campanha(def, &ids, &rec.partidas, herdado),
        partidas: &rec.partidas,
        // um numero por clube da fase: nao depende do subgrupo empatado
        sorteio: ids.iter().map(|&c| (c, rng.next_u32())).collect(),
    })
}

/// Goleador da competicao.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Artilheiro {
    pub jogador: PlayerId,
    pub clube: ClubId,
    pub gols: u32,
}

/// Artilharia: mais gols primeiro, empate por `PlayerId`.
pub fn artilharia(rec: &LeagueRecord) -> Vec<Artilheiro> {
    let mut v: Vec<Artilheiro> = rec
        .gols
        .iter()
        .map(|(&jogador, &(clube, gols))| Artilheiro {
            jogador,
            clube,
            gols,
        })
        .collect();
    v.sort_by(|a, b| b.gols.cmp(&a.gols).then(a.jogador.cmp(&b.jogador)));
    v
}

#[cfg(test)]
mod tests;

//! Recordes historicos do clube e da liga (FR-46, AD-25): resumos leves
//! atualizados no `PostMatch` e nunca podados na compactacao da `Virada`.
//! Titulos e artilharia por temporada ja ficam no
//! [`SeasonArchive`](crate::SeasonArchive); aqui so o que nao da para derivar.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{ClubId, Command, CompetitionId, Date, EventPriority, GameEventKind, PlayerId, World};

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecordsBook {
    pub clubes: BTreeMap<ClubId, ClubRecords>,
    pub competicoes: BTreeMap<CompetitionId, CompetitionRecords>,
    /// Épico 11: a maior transferência da história. Dono: etapa `Market`.
    #[serde(default)]
    pub maior_transferencia: Option<RecordeTransferencia>,
}

/// A maior transferência, guardada sem depender do contrato.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecordeTransferencia {
    pub jogador: PlayerId,
    pub de: ClubId,
    pub para: ClubId,
    pub valor: crate::Money,
    pub data: Date,
}

/// Um placar marcante, sem o `MatchId`: a partida e podada na virada.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Placar {
    pub data: Date,
    pub mandante: ClubId,
    pub visitante: ClubId,
    pub gols_mandante: u8,
    pub gols_visitante: u8,
}

impl Placar {
    pub const fn margem(&self) -> u8 {
        self.gols_mandante.abs_diff(self.gols_visitante)
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClubRecords {
    /// A vitoria de maior margem; no empate fica a primeira.
    pub maior_goleada: Option<Placar>,
    /// Gols oficiais de cada atleta pelo clube.
    // ponytail: um contador por artilheiro que ja marcou; vira top-N se o save
    // pesar em saves de muitas decadas
    pub gols: BTreeMap<PlayerId, u32>,
    pub artilheiro: Option<(PlayerId, u32)>,
    /// Jogos sem perder da sequencia em curso.
    pub invicto_atual: u16,
    /// A maior sequencia ja encerrada; o recorde e o maior dos dois.
    pub invicto_encerrado: u16,
    /// Item 19 de 16/12/2026: o retrospecto oficial contra cada rival (so
    /// classicos), para a ficha do clube. Nunca podado.
    #[serde(default)]
    pub classicos: BTreeMap<ClubId, Retrospecto>,
}

/// Item 19: vitorias, empates, derrotas e gols de um clube contra outro.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Retrospecto {
    pub vitorias: u16,
    pub empates: u16,
    pub derrotas: u16,
    pub gols_pro: u16,
    pub gols_contra: u16,
}

impl ClubRecords {
    pub fn maior_invencibilidade(&self) -> u16 {
        self.invicto_atual.max(self.invicto_encerrado)
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompetitionRecords {
    pub maior_goleada: Option<Placar>,
}

fn supera(novo: &Placar, atual: Option<&Placar>) -> bool {
    atual.is_none_or(|g| novo.margem() > g.margem())
}

/// O clube do tecnico do usuario, se empregado.
fn clube_do_usuario(world: &World) -> Option<ClubId> {
    let coach = world.tecnico_do_usuario()?;
    world
        .clubes
        .iter()
        .find(|(_, c)| c.tecnico == coach && c.selecao.is_none())
        .map(|(id, _)| id)
}

/// Os recordes depois das partidas oficiais do dia, e os eventos dos recordes
/// superados nos jogos do clube do usuario (o resto do mundo nao inunda o feed).
pub(crate) fn comandos(world: &World) -> Vec<Command> {
    let mut book = world.recordes.clone();
    let usuario = clube_do_usuario(world);
    let mut eventos = Vec::new();
    for sumula in &world.pos_jogo {
        let Ok(f) = world.partidas.get(sumula.partida) else {
            continue;
        };
        let (Some(r), Some(fase)) = (f.resultado, f.fase) else {
            continue;
        };
        let placar = Placar {
            data: f.data,
            mandante: f.mandante,
            visitante: f.visitante,
            gols_mandante: r.gols_mandante,
            gols_visitante: r.gols_visitante,
        };
        let avisa = usuario.is_some_and(|u| u == f.mandante || u == f.visitante);
        let mut emitir = |kind| {
            if avisa {
                eventos.push(Command::Emit {
                    priority: EventPriority::Feed,
                    kind,
                });
            }
        };
        let comp = book.competicoes.entry(fase.competicao).or_default();
        if placar.margem() > 0 && supera(&placar, comp.maior_goleada.as_ref()) {
            if comp.maior_goleada.is_some() {
                emitir(GameEventKind::RecordeDeGoleada {
                    clube: if r.gols_mandante > r.gols_visitante {
                        f.mandante
                    } else {
                        f.visitante
                    },
                    competicao: Some(fase.competicao),
                });
            }
            comp.maior_goleada = Some(placar);
        }
        let classico = world.rivais(f.mandante, f.visitante);
        for (clube, adversario, pro, contra) in [
            (f.mandante, f.visitante, r.gols_mandante, r.gols_visitante),
            (f.visitante, f.mandante, r.gols_visitante, r.gols_mandante),
        ] {
            let meu = usuario == Some(clube);
            let rec = book.clubes.entry(clube).or_default();
            if classico {
                let x = rec.classicos.entry(adversario).or_default();
                match pro.cmp(&contra) {
                    std::cmp::Ordering::Greater => x.vitorias = x.vitorias.saturating_add(1),
                    std::cmp::Ordering::Equal => x.empates = x.empates.saturating_add(1),
                    std::cmp::Ordering::Less => x.derrotas = x.derrotas.saturating_add(1),
                }
                x.gols_pro = x.gols_pro.saturating_add(u16::from(pro));
                x.gols_contra = x.gols_contra.saturating_add(u16::from(contra));
            }
            if pro > contra && supera(&placar, rec.maior_goleada.as_ref()) {
                if meu && rec.maior_goleada.is_some() {
                    emitir(GameEventKind::RecordeDeGoleada {
                        clube,
                        competicao: None,
                    });
                }
                rec.maior_goleada = Some(placar);
            }
            if pro >= contra {
                rec.invicto_atual = rec.invicto_atual.saturating_add(1);
                // uma vez por sequencia: quando passa a maior ja encerrada
                if meu
                    && rec.invicto_encerrado > 0
                    && rec.invicto_atual == rec.invicto_encerrado + 1
                {
                    emitir(GameEventKind::RecordeDeInvencibilidade {
                        clube,
                        jogos: rec.invicto_atual,
                    });
                }
            } else {
                rec.invicto_encerrado = rec.maior_invencibilidade();
                rec.invicto_atual = 0;
            }
            for a in sumula
                .atuacoes
                .iter()
                .filter(|a| a.clube == clube && a.gols > 0)
            {
                let total = rec.gols.entry(a.jogador).or_default();
                *total += u32::from(a.gols);
                let total = *total;
                if rec.artilheiro.is_none_or(|(_, g)| total > g) {
                    let outro = rec.artilheiro.is_some_and(|(p, _)| p != a.jogador);
                    if meu && outro {
                        emitir(GameEventKind::RecordeDeArtilheiro {
                            clube,
                            jogador: a.jogador,
                            gols: total,
                        });
                    }
                    rec.artilheiro = Some((a.jogador, total));
                }
            }
        }
    }
    if book == world.recordes {
        return eventos;
    }
    let mut out = vec![Command::DefinirRecordes(Box::new(book))];
    out.extend(eventos);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::match_sim::tests::world;
    use crate::{Atuacao, CoreError, FaseId, MatchId, MatchResult, PostMatch, Sumula, run_day};

    fn jogo(w: &mut World, gm: u8, gv: u8, gols_de: Option<PlayerId>) -> Result<(), CoreError> {
        let f = w.partidas.get_mut(MatchId(0))?;
        f.fase = Some(FaseId {
            competicao: CompetitionId(0),
            fase: 0,
        });
        f.resultado = Some(MatchResult {
            gols_mandante: gm,
            gols_visitante: gv,
            acrescimos: [0, 0],
            penaltis: None,
            vencedor_desempate: None,
        });
        w.pos_jogo = vec![Sumula {
            partida: MatchId(0),
            atuacoes: gols_de
                .map(|j| Atuacao {
                    clube: ClubId(0),
                    gols: gm,
                    minutos: 90,
                    ..Atuacao::nova(j)
                })
                .into_iter()
                .collect(),
        }];
        run_day(w, &[&PostMatch { seed: 0 }]).map(drop)
    }

    #[test]
    fn recordes_acompanham_goleada_artilheiro_e_invencibilidade() -> Result<(), CoreError> {
        let mut w = world()?;
        jogo(&mut w, 2, 0, Some(PlayerId(0)))?;
        jogo(&mut w, 5, 1, Some(PlayerId(1)))?;
        jogo(&mut w, 1, 1, None)?;
        let casa = &w.recordes.clubes[&ClubId(0)];
        assert_eq!(casa.maior_goleada.map(|p| p.margem()), Some(4));
        assert_eq!(casa.artilheiro, Some((PlayerId(1), 5)));
        assert_eq!(casa.gols[&PlayerId(0)], 2);
        assert_eq!(casa.maior_invencibilidade(), 3);
        let fora = &w.recordes.clubes[&ClubId(1)];
        assert_eq!(fora.maior_goleada, None);
        assert_eq!((fora.invicto_atual, fora.invicto_encerrado), (1, 0));
        let liga = &w.recordes.competicoes[&CompetitionId(0)];
        assert_eq!(liga.maior_goleada.map(|p| p.gols_mandante), Some(5));

        // a derrota encerra a sequencia, que fica como recorde
        jogo(&mut w, 0, 1, None)?;
        let casa = &w.recordes.clubes[&ClubId(0)];
        assert_eq!((casa.invicto_atual, casa.invicto_encerrado), (0, 3));

        // amistoso nao conta
        let antes = w.recordes.clone();
        w.partidas.get_mut(MatchId(0))?.fase = None;
        w.partidas.get_mut(MatchId(0))?.resultado = None;
        w.pos_jogo = vec![Sumula {
            partida: MatchId(0),
            atuacoes: Vec::new(),
        }];
        run_day(&mut w, &[&PostMatch { seed: 0 }])?;
        assert_eq!(w.recordes, antes);
        Ok(())
    }

    /// Item 19: o classico entra no retrospecto dos dois lados; jogo comum, nao.
    #[test]
    fn classico_acumula_o_retrospecto_dos_rivais() -> Result<(), CoreError> {
        let mut w = world()?;
        jogo(&mut w, 1, 0, None)?;
        assert!(w.recordes.clubes[&ClubId(0)].classicos.is_empty());
        w.clubes.get_mut(ClubId(0))?.rivais = vec![ClubId(1)];
        jogo(&mut w, 2, 1, None)?;
        jogo(&mut w, 0, 0, None)?;
        let casa = w.recordes.clubes[&ClubId(0)].classicos[&ClubId(1)];
        let fora = w.recordes.clubes[&ClubId(1)].classicos[&ClubId(0)];
        assert_eq!((casa.vitorias, casa.empates, casa.derrotas), (1, 1, 0));
        assert_eq!((fora.vitorias, fora.empates, fora.derrotas), (0, 1, 1));
        assert_eq!((casa.gols_pro, casa.gols_contra), (2, 1));
        Ok(())
    }
}

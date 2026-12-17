//! O desempate do mata-mata: quem esta na frente no confronto, a passagem para
//! a prorrogacao e a disputa de penaltis, uma cobranca por passo.

use std::cmp::{Ordering, Reverse};

use serde::{Deserialize, Serialize};
use uaifoot_rules::{Attribute, Position};

use super::minute::{PENALTI_BASE, PENALTI_DEFENDIDO, goleiro, ponderar, reentrar};
use super::{EmCampo, MatchPhase, MatchState, PENALTIS, Team, stream};
use crate::{ClubId, CoreError, GameEventKind, PlayerId, Sampling, World};

/// Caracteristicas do pack que pesam na cobranca.
const COBRADOR: &str = "CobradorDeFalta";
const PEGADOR: &str = "PegadorDePenalti";
// Pesos em pontos-base; a calibragem fina e da Story 2.10.
const BONUS_CARACTERISTICA: u32 = 11_000;
/// Nenhuma cobranca e certa, para um lado ou para o outro: a disputa acaba.
const CHANCE_MINIMA: u16 = 500;
const CHANCE_MAXIMA: u16 = 9_500;

/// Como o empate no confronto se resolve.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum TiebreakMode {
    #[default]
    None,
    ExtraTimeThenPenalties,
    PenaltiesOnly,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ShootoutKickOutcome {
    Scored,
    Saved,
    /// Trave ou fora.
    Missed,
}

/// Uma cobranca da disputa.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ShootoutKickRecord {
    /// A partir de 1, contando os dois times.
    pub order: u8,
    /// O clube do cobrador.
    pub club: ClubId,
    pub taker: PlayerId,
    pub keeper: PlayerId,
    pub outcome: ShootoutKickOutcome,
}

/// A disputa de penaltis em andamento ou encerrada.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Shootout {
    /// Mandante e visitante.
    pub placar: [u8; 2],
    pub cobrancas: Vec<ShootoutKickRecord>,
    /// A ordem dos cobradores de cada time, repetida quando acaba.
    pub filas: [Vec<PlayerId>; 2],
    /// O lado que cobra primeiro.
    pub primeiro: usize,
}

impl MatchState {
    /// O lado na frente somando o agregado anterior; `None` = empate.
    pub(super) fn lider_do_confronto(&self) -> Option<usize> {
        let (casa, fora) = self.prior_aggregate.unwrap_or_default();
        let total = |lado: usize, antes| u16::from(self.times[lado].gols) + u16::from(antes);
        match total(0, casa).cmp(&total(1, fora)) {
            Ordering::Greater => Some(0),
            Ordering::Less => Some(1),
            Ordering::Equal => None,
        }
    }

    /// Fim do segundo tempo, regulamentar ou extra: apito final, prorrogacao
    /// ou penaltis.
    pub(super) fn decidir_confronto(&mut self, eventos: &mut Vec<GameEventKind>) {
        let extra = self.fase == MatchPhase::ExtraSecondHalf;
        let lider = self.lider_do_confronto();
        self.fase = match (self.tiebreak, lider) {
            (TiebreakMode::None, _) => MatchPhase::Encerrada,
            (_, Some(lado)) => {
                if extra {
                    self.vencedor_desempate = Some(self.times[lado].clube);
                }
                MatchPhase::Encerrada
            }
            (TiebreakMode::ExtraTimeThenPenalties, None) if !extra => {
                eventos.push(GameEventKind::ExtraTimeStarted {
                    partida: self.partida,
                });
                MatchPhase::ExtraFirstHalf
            }
            (_, None) => MatchPhase::PenaltyShootout,
        };
    }

    /// Sorteia quem comeca e monta as filas com quem esta em campo; o time com
    /// mais gente exclui os piores de linha ate igualar o outro.
    fn abrir_disputa(&mut self, world: &World, seed: u64) -> Result<Shootout, CoreError> {
        reentrar(self, true);
        let [casa, fora] = &self.times;
        let menor = casa.jogadores.len().min(fora.jogadores.len());
        let filas = [
            fila_de_cobradores(world, casa, menor)?,
            fila_de_cobradores(world, fora, menor)?,
        ];
        let primeiro = stream(self, seed, PENALTIS, Some(0)).below(2)? as usize;
        Ok(Shootout {
            placar: [0; 2],
            cobrancas: Vec::new(),
            filas,
            primeiro,
        })
    }

    /// FR-58: os cobradores de `lado` que ainda nao bateram nesta volta da
    /// fila, o proximo primeiro; vazio fora da disputa.
    pub fn proximos_cobradores(&self, world: &World, lado: usize) -> Vec<PlayerId> {
        if self.fase != MatchPhase::PenaltyShootout || lado > 1 {
            return Vec::new();
        }
        let (fila, feitas) = match &self.penaltis {
            Some(d) => (d.filas[lado].clone(), self.batidas(d, lado)),
            None => {
                let [casa, fora] = &self.times;
                let menor = casa.jogadores.len().min(fora.jogadores.len());
                let fila = fila_de_cobradores(world, &self.times[lado], menor).unwrap_or_default();
                (fila, 0)
            }
        };
        match feitas.checked_rem(fila.len()) {
            Some(p) => fila[p..].to_vec(),
            None => Vec::new(),
        }
    }

    /// Cobrancas ja feitas por `lado`.
    fn batidas(&self, d: &Shootout, lado: usize) -> usize {
        let clube = self.times[lado].clube;
        d.cobrancas.iter().filter(|c| c.club == clube).count()
    }

    /// FR-58: `jogador`, que ainda nao bateu nesta volta, cobra o proximo
    /// penalti de `lado`; os outros seguem na ordem.
    pub(super) fn escolher_batedor(
        &mut self,
        world: &World,
        seed: u64,
        lado: usize,
        jogador: PlayerId,
    ) -> Result<(), CoreError> {
        let recusa = |motivo| CoreError::AcaoInvalida { motivo };
        if self.fase != MatchPhase::PenaltyShootout || lado > 1 {
            return Err(recusa("fora da disputa de penaltis"));
        }
        let mut disputa = match self.penaltis.take() {
            Some(d) => d,
            None => self.abrir_disputa(world, seed)?,
        };
        let feitas = self.batidas(&disputa, lado);
        let fila = &mut disputa.filas[lado];
        let proximo = feitas.checked_rem(fila.len()).unwrap_or(0);
        let r = match fila.iter().position(|&j| j == jogador) {
            Some(i) if i >= proximo => {
                let j = fila.remove(i);
                fila.insert(proximo, j);
                Ok(())
            }
            _ => Err(recusa("o jogador ja bateu ou nao esta em campo")),
        };
        self.penaltis = Some(disputa);
        r
    }

    /// 4.3, item 5: a ordem inteira dos cobradores de `lado`, escolhida antes
    /// da 1a cobranca dele. `ordem` traz quem bate primeiro, sem repetir e so
    /// com gente da fila de agora; quem ficou de fora segue depois, na ordem
    /// de antes (a fila mantem o tamanho e o corte do time com mais gente).
    pub(super) fn ordenar_batedores(
        &mut self,
        world: &World,
        seed: u64,
        lado: usize,
        ordem: &[PlayerId],
    ) -> Result<(), CoreError> {
        let recusa = |motivo| CoreError::AcaoInvalida { motivo };
        if self.fase != MatchPhase::PenaltyShootout || lado > 1 {
            return Err(recusa("fora da disputa de penaltis"));
        }
        let mut disputa = match self.penaltis.take() {
            Some(d) => d,
            None => self.abrir_disputa(world, seed)?,
        };
        let fila = &disputa.filas[lado];
        let repetido = ordem
            .iter()
            .enumerate()
            .any(|(i, id)| ordem[..i].contains(id));
        let r = if self.batidas(&disputa, lado) > 0 {
            Err(recusa("a ordem se escolhe antes da primeira cobranca"))
        } else if ordem.is_empty() || repetido {
            Err(recusa("ordem vazia ou com cobrador repetido"))
        } else if ordem.iter().any(|id| !fila.contains(id)) {
            Err(recusa("o cobrador nao esta na fila da disputa"))
        } else {
            let resto = fila.iter().filter(|id| !ordem.contains(id));
            let nova = ordem.iter().chain(resto).copied().collect();
            disputa.filas[lado] = nova;
            Ok(())
        };
        self.penaltis = Some(disputa);
        r
    }

    /// A proxima cobranca da disputa; a que decide encerra a partida.
    pub(super) fn cobrar_penalti_da_disputa(
        &mut self,
        world: &World,
        seed: u64,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<(), CoreError> {
        let mut disputa = match self.penaltis.take() {
            Some(disputa) => disputa,
            None => self.abrir_disputa(world, seed)?,
        };
        let feitas = disputa.cobrancas.len();
        let lado = (disputa.primeiro + feitas) % 2;
        let (ataque, defesa) = (&self.times[lado], &self.times[1 - lado]);
        let fila = &disputa.filas[lado];
        // as duas filas alternam: a vez deste lado e a metade do total
        let taker = (feitas / 2)
            .checked_rem(fila.len())
            .and_then(|i| fila.get(i).copied())
            .ok_or(CoreError::InvalidRange)?;
        let keeper = goleiro(defesa)?;
        let cobrador = nota_cobrador(world, em_campo_na_disputa(ataque, taker)?)?;
        let pegador = nota_pegador(world, defesa, em_campo_na_disputa(defesa, keeper)?)?;
        let chance = ponderar(PENALTI_BASE, cobrador, pegador).clamp(CHANCE_MINIMA, CHANCE_MAXIMA);
        let tique = u16::try_from(feitas + 1).map_err(|_| CoreError::InvalidRange)?;
        let mut rng = stream(self, seed, PENALTIS, Some(tique));
        let outcome = if rng.chance_bps(chance)? {
            disputa.placar[lado] = disputa.placar[lado].saturating_add(1);
            ShootoutKickOutcome::Scored
        } else if rng.chance_bps(PENALTI_DEFENDIDO)? {
            ShootoutKickOutcome::Saved
        } else {
            ShootoutKickOutcome::Missed
        };
        let cobranca = ShootoutKickRecord {
            order: u8::try_from(tique).unwrap_or(u8::MAX),
            club: ataque.clube,
            taker,
            keeper,
            outcome,
        };
        disputa.cobrancas.push(cobranca);
        eventos.push(GameEventKind::PenaltyShootoutKick {
            partida: self.partida,
            cobranca,
            placar: disputa.placar,
        });
        let total = feitas + 1;
        let mut batidas = [total / 2; 2];
        batidas[disputa.primeiro] = total.div_ceil(2);
        let serie = usize::from(self.leis.desempate.penaltis_cobrancas);
        if let Some(vencedor) = vencedor_da_disputa(disputa.placar, batidas, serie) {
            let vencedor = self.times[vencedor].clube;
            self.vencedor_desempate = Some(vencedor);
            self.fase = MatchPhase::Encerrada;
            eventos.push(GameEventKind::PenaltyShootoutEnded {
                partida: self.partida,
                vencedor,
                placar: disputa.placar,
            });
        }
        self.penaltis = Some(disputa);
        Ok(())
    }
}

/// Na serie inicial, vence quem o outro ja nao alcanca com o que falta; nas
/// alternadas sucessivas, quem estiver na frente com o mesmo numero de
/// cobrancas.
fn vencedor_da_disputa(placar: [u8; 2], batidas: [usize; 2], serie: usize) -> Option<usize> {
    let alternadas = batidas.iter().any(|&b| b > serie);
    if alternadas && batidas[0] != batidas[1] {
        return None;
    }
    (0..2).find(|&lado| {
        let outro = 1 - lado;
        let restam = if alternadas {
            0
        } else {
            serie - batidas[outro]
        };
        usize::from(placar[lado]) > usize::from(placar[outro]) + restam
    })
}

/// Os cobradores designados na ordem escolhida, depois do melhor ao pior
/// (empate, o menor ID) e o goleiro por ultimo; so `tamanho`, cortando do fim
/// sem nunca excluir o goleiro.
fn fila_de_cobradores(
    world: &World,
    time: &Team,
    tamanho: usize,
) -> Result<Vec<PlayerId>, CoreError> {
    let mut fila = Vec::with_capacity(time.jogadores.len());
    for j in &time.jogadores {
        let nota = nota_cobrador(world, j)?;
        let ordem = time.tatica.penaltis.iter().position(|&id| id == j.id);
        let goleiro = j.posicao == Position::Gol;
        let chave = (ordem.unwrap_or(usize::MAX), goleiro, Reverse(nota), j.id);
        fila.push(chave);
    }
    fila.sort_unstable();
    while fila.len() > tamanho {
        let Some(corte) = fila.iter().rposition(|&(_, goleiro, ..)| !goleiro) else {
            break;
        };
        fila.remove(corte);
    }
    Ok(fila.into_iter().map(|(.., id)| id).collect())
}

fn em_campo_na_disputa(time: &Team, id: PlayerId) -> Result<&EmCampo, CoreError> {
    time.jogadores
        .iter()
        .find(|j| j.id == id)
        .ok_or(CoreError::NotFound {
            kind: "jogador em campo",
            id: id.0,
        })
}

/// Finalizacao (metade), decisao e temperamento, mais a caracteristica.
fn nota_cobrador(world: &World, j: &EmCampo) -> Result<u32, CoreError> {
    let p = world.jogadores.get(j.id)?;
    let mental = |atributo| j.ajustar(u32::from(p.atributos.get(atributo)) * 100);
    let nota =
        (2 * j.finalizacao + mental(Attribute::Decisao) + mental(Attribute::Temperamento)) / 4;
    Ok(com_caracteristica(nota, p, COBRADOR))
}

/// Reflexo e posicionamento de goleiro, com o dia dele e a caracteristica.
fn nota_pegador(world: &World, time: &Team, j: &EmCampo) -> Result<u32, CoreError> {
    let p = world.jogadores.get(j.id)?;
    let goleiro = &p.atributos.goleiro;
    let base = (u32::from(goleiro.reflexo) + u32::from(goleiro.posicionamento)) * 50;
    let nota = u64::from(j.ajustar(base)) * u64::from(time.dia_do_goleiro) / 10_000;
    Ok(com_caracteristica(nota as u32, p, PEGADOR))
}

fn com_caracteristica(nota: u32, p: &crate::Player, caracteristica: &str) -> u32 {
    if p.caracteristicas.iter().any(|t| t.0 == caracteristica) {
        (u64::from(nota) * u64::from(BONUS_CARACTERISTICA) / 10_000) as u32
    } else {
        nota
    }
}

#[cfg(test)]
mod tests;

//! Entrada, estado e resultado de uma partida, e os fatores do apito inicial.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use uaifoot_rules::{Attribute, Position};

use super::{ACRESCIMOS, PRE_JOGO, stream};
use crate::{
    ClubId, CoreError, Date, MatchId, Player, PlayerId, Sampling, TipoPartida, World,
    forca_efetiva_posicao,
};

/// Titulares por time.
const TITULARES: usize = 11;
/// A formacao da escalacao automatica.
const FORMACAO: [Position; TITULARES] = [
    Position::Gol,
    Position::Zag,
    Position::Zag,
    Position::Ld,
    Position::Le,
    Position::Vol,
    Position::Mc,
    Position::Mei,
    Position::Pd,
    Position::Pe,
    Position::Ca,
];

/// Fator do mandante.
const FATOR_CASA_BPS: u32 = 10_500;
/// Chance de cada goleiro estar no seu dia, e o quanto isso o melhora.
const CHANCE_DIA_DO_GOLEIRO_BPS: u16 = 800;
const BONUS_DIA_DO_GOLEIRO_BPS: u32 = 2_000;
/// Diferenca de forca media (pontos-base) que faz de um time o "pequeno".
const DIFERENCA_JOGO_DA_VIDA_BPS: u32 = 600;

/// Os onze escalados de um clube, cada um na sua posicao.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Lineup {
    pub clube: ClubId,
    pub titulares: Vec<(Position, PlayerId)>,
}

/// Tudo que define uma partida, alem do mundo e da seed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchInput {
    pub partida: MatchId,
    pub data: Date,
    pub tipo: TipoPartida,
    pub mandante: Lineup,
    pub visitante: Lineup,
    /// Nivel de caos, `0..=100`.
    pub caos: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MatchPhase {
    PrimeiroTempo,
    SegundoTempo,
    Encerrada,
}

/// O placar final.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MatchResult {
    pub gols_mandante: u8,
    pub gols_visitante: u8,
    /// Minutos de acrescimo de cada tempo.
    pub acrescimos: [u8; 2],
}

/// Um jogador em campo, com as notas ja ajustadas pelos fatores da partida.
/// Todas em pontos-base de um atributo 100 (podem passar de 10_000).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EmCampo {
    pub id: PlayerId,
    pub posicao: Position,
    /// Forca na posicao: atributos x encaixe x moral x condicao x mando x dia.
    pub forca: u32,
    pub finalizacao: u32,
    pub cruzamento: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Team {
    pub clube: ClubId,
    pub jogadores: Vec<EmCampo>,
    pub meio: u32,
    pub ataque: u32,
    pub defesa: u32,
    pub goleiro: u32,
    pub gols: u8,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchState {
    pub partida: MatchId,
    pub data: Date,
    pub fase: MatchPhase,
    /// Minutos ja jogados no tempo atual, acrescimos inclusos.
    pub minuto_do_tempo: u8,
    pub acrescimos: [u8; 2],
    /// Mandante e visitante.
    pub times: [Team; 2],
}

impl MatchState {
    /// Confere as escalacoes e sorteia os acrescimos e os fatores do dia.
    pub fn new(world: &World, input: &MatchInput, seed: u64) -> Result<Self, CoreError> {
        let (casa, fora) = (&input.mandante, &input.visitante);
        if casa.clube == fora.clube {
            return Err(invalida(fora.clube, "o clube nao joga contra si mesmo"));
        }
        let medias = [media_base(world, casa)?, media_base(world, fora)?];
        let vazio = |clube| Team {
            clube,
            jogadores: Vec::new(),
            meio: 0,
            ataque: 0,
            defesa: 0,
            goleiro: 0,
            gols: 0,
        };
        let mut state = Self {
            partida: input.partida,
            data: input.data,
            fase: MatchPhase::PrimeiroTempo,
            minuto_do_tempo: 0,
            acrescimos: [0; 2],
            times: [vazio(casa.clube), vazio(fora.clube)],
        };
        let mut rng = stream(&state, seed, ACRESCIMOS, None);
        for acrescimo in &mut state.acrescimos {
            *acrescimo = 1 + rng.below(6)? as u8;
        }

        let mut rng = stream(&state, seed, PRE_JOGO, None);
        let amplitude = i32::from(amplitude_dia_bps(input.caos));
        for (lado, lineup) in [casa, fora].into_iter().enumerate() {
            let mando = if lado == 0 { FATOR_CASA_BPS } else { 10_000 };
            let pequeno = medias[1 - lado].saturating_sub(medias[lado]);
            let jogo_da_vida = if pequeno >= DIFERENCA_JOGO_DA_VIDA_BPS {
                10_000 + u32::from(bonus_jogo_da_vida_bps(input.caos, input.tipo))
            } else {
                10_000
            };
            let dia_do_goleiro = if rng.chance_bps(CHANCE_DIA_DO_GOLEIRO_BPS)? {
                10_000 + BONUS_DIA_DO_GOLEIRO_BPS
            } else {
                10_000
            };
            let mut jogadores = Vec::with_capacity(TITULARES);
            for &(posicao, id) in &lineup.titulares {
                let p = world.jogadores.get(id)?;
                let dia = 10_000 + rng.range_inclusive(-amplitude, amplitude)?;
                let goleiro = if posicao == Position::Gol {
                    dia_do_goleiro
                } else {
                    10_000
                };
                let fatores = [
                    // moral 1..=99: de -9,8% a +9,8%
                    9_000 + u32::from(p.estado.moral) * 20,
                    // condicao 0..=100: de -30% a 0
                    7_000 + u32::from(p.estado.condicao) * 30,
                    mando,
                    dia.unsigned_abs(),
                    jogo_da_vida,
                    goleiro,
                ];
                let ajustar = |valor: u32| {
                    fatores
                        .iter()
                        .fold(valor, |v, &f| (u64::from(v) * u64::from(f) / 10_000) as u32)
                };
                // a mesma perda de familiaridade que a forca ja leva
                let perda = world
                    .regras_jogadores
                    .perda_familiaridade_bps(p.familiaridade(posicao));
                let encaixe = u32::from(10_000u16.saturating_sub(perda));
                let atributo = |a| u32::from(p.atributos.get(a)) * encaixe / 100;
                jogadores.push(EmCampo {
                    id,
                    posicao,
                    forca: ajustar(u32::from(forca_efetiva_posicao(
                        p,
                        posicao,
                        &world.regras_jogadores,
                    ))),
                    finalizacao: ajustar(atributo(Attribute::Finalizacao)),
                    cruzamento: ajustar(atributo(Attribute::Cruzamento)),
                });
            }
            let team = &mut state.times[lado];
            team.meio = setor(&jogadores, peso_meio);
            team.ataque = setor(&jogadores, peso_ataque);
            team.defesa = setor(&jogadores, peso_defesa);
            team.goleiro = setor(&jogadores, |p| u32::from(p == Position::Gol));
            team.jogadores = jogadores;
        }
        Ok(state)
    }

    /// O placar ate aqui.
    pub fn resultado(&self) -> MatchResult {
        MatchResult {
            gols_mandante: self.times[0].gols,
            gols_visitante: self.times[1].gols,
            acrescimos: self.acrescimos,
        }
    }
}

/// Amplitude do fator do dia por jogador: 5% no caos 0, 10% no 50 e 18% no 100.
pub fn amplitude_dia_bps(caos: u8) -> u16 {
    let caos = u16::from(caos.min(100));
    if caos <= 50 {
        500 + caos * 10
    } else {
        1_000 + (caos - 50) * 16
    }
}

/// Bonus do time pequeno contra o grande: de 2% a 6% pelo caos, e metade a mais
/// em copa e classico.
pub fn bonus_jogo_da_vida_bps(caos: u8, tipo: TipoPartida) -> u16 {
    let base = 200 + u16::from(caos.min(100)) * 4;
    match tipo {
        TipoPartida::Amistoso | TipoPartida::Liga => base,
        TipoPartida::Copa | TipoPartida::Classico => base + base / 2,
    }
}

/// Os profissionais aptos mais fortes em cada posicao de um 4-3-3. Juniores
/// nunca entram; sem goleiro apto, um jogador de linha vai para o gol.
// ponytail: guloso, posicao a posicao; a autoescalacao da Story 2.7 substitui
pub fn escalar_automatico(world: &World, clube: ClubId) -> Result<Lineup, CoreError> {
    let mut livres: Vec<(PlayerId, &Player)> = Vec::new();
    for &id in &world.clubes.get(clube)?.profissionais {
        let p = world.jogadores.get(id)?;
        if apto(p) {
            livres.push((id, p));
        }
    }
    let mut titulares = Vec::with_capacity(TITULARES);
    for posicao in FORMACAO {
        let melhor = livres.iter().enumerate().max_by_key(|(_, (id, p))| {
            let forca = forca_efetiva_posicao(p, posicao, &world.regras_jogadores);
            // empate: o menor ID
            (forca, std::cmp::Reverse(*id))
        });
        let Some((indice, _)) = melhor else {
            return Err(invalida(clube, "menos de 11 jogadores aptos"));
        };
        titulares.push((posicao, livres.remove(indice).0));
    }
    Ok(Lineup { clube, titulares })
}

fn apto(p: &Player) -> bool {
    p.estado.lesao == 0 && p.estado.suspensao == 0
}

fn invalida(clube: ClubId, motivo: &'static str) -> CoreError {
    CoreError::InvalidLineup {
        clube: clube.0,
        motivo,
    }
}

/// Valida a escalacao e devolve a forca media dela, sem os fatores do dia.
fn media_base(world: &World, lineup: &Lineup) -> Result<u32, CoreError> {
    let clube = world.clubes.get(lineup.clube)?;
    let erro = |motivo| Err(invalida(lineup.clube, motivo));
    if lineup.titulares.len() != TITULARES {
        return erro("sao 11 titulares");
    }
    let goleiros = lineup.titulares.iter().filter(|t| t.0 == Position::Gol);
    if goleiros.count() != 1 {
        return erro("e exatamente um goleiro");
    }
    let mut vistos = BTreeSet::new();
    let mut soma = 0;
    for &(posicao, id) in &lineup.titulares {
        if !vistos.insert(id) {
            return erro("jogador repetido");
        }
        if !clube.profissionais.contains(&id) && !clube.juniores.contains(&id) {
            return erro("jogador de outro clube");
        }
        let p = world.jogadores.get(id)?;
        if !apto(p) {
            return erro("jogador lesionado ou suspenso");
        }
        soma += u32::from(forca_efetiva_posicao(p, posicao, &world.regras_jogadores));
    }
    Ok(soma / TITULARES as u32)
}

/// Media das forcas, ponderada pelo papel de cada posicao no setor.
fn setor(jogadores: &[EmCampo], peso: impl Fn(Position) -> u32) -> u32 {
    let (soma, total) = jogadores.iter().fold((0u64, 0u64), |(s, t), j| {
        let w = u64::from(peso(j.posicao));
        (s + u64::from(j.forca) * w, t + w)
    });
    soma.checked_div(total).unwrap_or(0) as u32
}

/// Quanto a posicao disputa o meio-campo.
pub(super) fn peso_meio(posicao: Position) -> u32 {
    match posicao {
        Position::Gol => 0,
        Position::Zag | Position::Sa | Position::Ca => 1,
        Position::Ld | Position::Le | Position::Ala | Position::Pd | Position::Pe => 2,
        Position::Vol | Position::Mei => 4,
        Position::Mc => 5,
    }
}

/// Quanto a posicao participa do ataque.
pub(super) fn peso_ataque(posicao: Position) -> u32 {
    match posicao {
        Position::Gol => 0,
        Position::Zag | Position::Ld | Position::Le | Position::Ala | Position::Vol => 1,
        Position::Mc => 2,
        Position::Mei => 4,
        Position::Pd | Position::Pe | Position::Sa => 5,
        Position::Ca => 6,
    }
}

/// Quanto a posicao participa da defesa.
pub(super) fn peso_defesa(posicao: Position) -> u32 {
    match posicao {
        Position::Gol => 0,
        Position::Mei | Position::Pd | Position::Pe | Position::Sa | Position::Ca => 1,
        Position::Mc => 2,
        Position::Ala | Position::Vol => 4,
        Position::Ld | Position::Le => 5,
        Position::Zag => 6,
    }
}

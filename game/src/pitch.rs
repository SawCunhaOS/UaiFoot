//! O campo 2D da partida ao vivo: so apresentacao. Cada titular da escalacao
//! vira um disco; a bola fica no pe de quem a tem, troca de dono em passes
//! entre os lances e, quando o motor narra um lance, vai para o jogador dele e
//! para onde o lance aconteceu (chute, gol, escanteio, defesa).
//!
//! Coordenadas em % do campo: x 0 = gol do mandante, 100 = gol do visitante.

use std::collections::{BTreeMap, BTreeSet};

use bevy::math::Vec2;

/// `(lado, indice)` de um disco; lado 0 = mandante.
pub type Slot = (usize, usize);

/// Setor pela posicao do motor (`GOL`, `ZAG`, ...): 0 gol, 1 defesa, 2 meio, 3 ataque.
fn sector(pos: &str) -> usize {
    match pos {
        "GOL" => 0,
        "ZAG" | "LD" | "LE" | "ALA" => 1,
        "VOL" | "MC" | "MEI" => 2,
        _ => 3,
    }
}

/// Lado do campo: 0 esquerda (topo da tela para o mandante), 1 meio, 2 direita.
fn flank(pos: &str) -> usize {
    match pos {
        "LE" | "PE" => 0,
        "LD" | "PD" => 2,
        _ => 1,
    }
}

pub struct Pitch {
    slots: BTreeMap<u32, Slot>,
    /// A forma de cada lado, ja espelhada para o visitante.
    shape: [Vec<Vec2>; 2],
    pub pos: [Vec<Vec2>; 2],
    pub label: [Vec<String>; 2],
    pub gone: BTreeSet<Slot>,
    pub carrier: Slot,
    /// Para onde o portador corre.
    spot: Vec2,
    pub ball: Vec2,
    /// Chute em curso: destino da bola e quanto falta para ela sair do pe.
    shot: Option<(Vec2, f32)>,
    pass_in: f32,
    rolls: u32,
}

/// Direcao de ataque do lado: +1 mandante, -1 visitante.
fn dir(side: usize) -> f32 {
    if side == 0 { 1.0 } else { -1.0 }
}

/// x no referencial do lado: `d` 0 = proprio gol, 100 = gol rival.
fn depth(side: usize, d: f32) -> f32 {
    if side == 0 { d } else { 100.0 - d }
}

impl Pitch {
    /// `lineups[lado]`: `(id, posicao, numero)` dos titulares.
    pub fn new(lineups: [Vec<(u32, String, String)>; 2]) -> Self {
        let mut slots = BTreeMap::new();
        let mut shape = [Vec::new(), Vec::new()];
        let mut label = [Vec::new(), Vec::new()];
        for (side, lineup) in lineups.into_iter().enumerate() {
            let mut l = lineup;
            l.sort_by_key(|(id, pos, _)| (sector(pos), flank(pos), *id));
            let mut per_sector = [0usize; 4];
            for (_, pos, _) in &l {
                per_sector[sector(pos)] += 1;
            }
            let mut seen = [0usize; 4];
            for (idx, (id, pos, num)) in l.into_iter().enumerate() {
                let s = sector(&pos);
                let n = per_sector[s] as f32;
                let i = seen[s] as f32;
                seen[s] += 1;
                let x = [5.0, 19.0, 33.0, 45.0][s];
                let y = (i + 1.0) / (n + 1.0) * 100.0;
                shape[side].push(Vec2::new(depth(side, x), y));
                label[side].push(if num.is_empty() {
                    (idx + 1).to_string()
                } else {
                    num
                });
                slots.insert(id, (side, idx));
            }
        }
        let pos = shape.clone();
        // saida de bola: o atacante mais centralizado do mandante
        let carrier = (0, shape[0].len().saturating_sub(1));
        Self {
            slots,
            shape,
            pos,
            label,
            gone: BTreeSet::new(),
            carrier,
            spot: Vec2::new(50.0, 50.0),
            ball: Vec2::new(50.0, 50.0),
            shot: None,
            pass_in: 0.8,
            rolls: 7,
        }
    }

    fn roll(&mut self, n: u32) -> u32 {
        // LCG de apresentacao; nada aqui afeta o resultado
        self.rolls = self.rolls.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.rolls >> 16) % n.max(1)
    }

    fn at(&self, s: Slot) -> Vec2 {
        self.pos[s.0].get(s.1).copied().unwrap_or(self.ball)
    }

    /// Um lance narrado pelo motor.
    pub fn on_event(
        &mut self,
        kind: &str,
        player: Option<u32>,
        other: Option<u32>,
        sent_off: bool,
    ) {
        let slot = player.and_then(|id| self.slots.get(&id).copied());
        if kind == "substituicaoFeita" {
            if let (Some(s), Some(entra)) = (slot, other) {
                self.slots.insert(entra, s);
            }
            return;
        }
        let Some(s) = slot else { return };
        if sent_off || kind == "cartaoVermelho" {
            self.gone.insert(s);
            if self.carrier == s {
                self.give_to_rival(s.0);
            }
            return;
        }
        let (side, _) = s;
        let y = |me: &mut Self| 20.0 + me.roll(60) as f32;
        let spot = match kind {
            "golMarcado" | "chuteDado" | "penaltiMarcado" => {
                let d = if kind == "penaltiMarcado" {
                    89.0
                } else {
                    78.0 + self.roll(10) as f32
                };
                Vec2::new(depth(side, d), 32.0 + self.roll(36) as f32)
            }
            "escanteioConquistado" => Vec2::new(
                depth(side, 99.0),
                if self.roll(2) == 0 { 2.0 } else { 98.0 },
            ),
            "impedimentoMarcado" => Vec2::new(depth(side, 80.0), y(self)),
            "defesaDificilFeita" => Vec2::new(depth(side, 4.0), 44.0 + self.roll(12) as f32),
            // falta, desarme, cartao: no lugar do lance, onde a bola esta
            _ => Vec2::new(self.ball.x, self.ball.y),
        };
        self.carrier = s;
        self.spot = spot;
        self.pass_in = 1.4;
        self.shot = match kind {
            "golMarcado" => Some((
                Vec2::new(depth(side, 101.0), 46.0 + self.roll(8) as f32),
                0.5,
            )),
            "chuteDado" => {
                // pra fora ou na mao do goleiro
                let y = if self.roll(2) == 0 { 30.0 } else { 70.0 };
                Some((Vec2::new(depth(side, 99.0), y), 0.5))
            }
            _ => None,
        };
    }

    fn alive(&self, side: usize) -> Vec<usize> {
        (0..self.pos[side].len())
            .filter(|&i| !self.gone.contains(&(side, i)))
            .collect()
    }

    fn nearest(&self, side: usize, p: Vec2, skip_gk: bool) -> Option<Slot> {
        self.alive(side)
            .into_iter()
            .filter(|&i| !(skip_gk && i == 0))
            .min_by(|&a, &b| {
                let da = self.pos[side][a].distance_squared(p);
                let db = self.pos[side][b].distance_squared(p);
                da.total_cmp(&db)
            })
            .map(|i| (side, i))
    }

    fn give_to_rival(&mut self, side: usize) {
        if let Some(s) = self.nearest(1 - side, self.ball, true) {
            self.carrier = s;
            self.spot = self.at(s);
        }
    }

    /// Passe entre os lances: em geral para um companheiro a frente; as vezes
    /// o rival intercepta.
    fn next_pass(&mut self) {
        let (side, me) = self.carrier;
        if self.roll(5) == 0 {
            self.give_to_rival(side);
            return;
        }
        let here = self.at(self.carrier);
        let mut options: Vec<usize> = self
            .alive(side)
            .into_iter()
            .filter(|&i| i != me && i != 0)
            .filter(|&i| (self.pos[side][i].x - here.x) * dir(side) > -8.0)
            .collect();
        if options.is_empty() {
            options = self.alive(side).into_iter().filter(|&i| i != me).collect();
        }
        if options.is_empty() {
            return;
        }
        let pick = options[self.roll(options.len() as u32) as usize];
        self.carrier = (side, pick);
        let p = self.at(self.carrier);
        self.spot = Vec2::new(p.x + dir(side) * 6.0, p.y);
    }

    /// Avanca a animacao `dt` segundos; `pass_every` e o ritmo dos passes.
    pub fn tick(&mut self, dt: f32, t: f32, pass_every: f32) {
        if let Some((_, delay)) = &mut self.shot {
            *delay -= dt;
        } else {
            self.pass_in -= dt;
            if self.pass_in <= 0.0 {
                self.next_pass();
                self.pass_in = pass_every * (0.7 + self.roll(8) as f32 * 0.1);
            }
        }
        // portador conduz para frente
        let (cs, _) = self.carrier;
        if self.shot.is_none() {
            self.spot.x = (self.spot.x + dir(cs) * dt * 3.0).clamp(3.0, 97.0);
        }
        let shift = Vec2::new((self.ball.x - 50.0) * 0.45, (self.ball.y - 50.0) * 0.22);
        let presser = self.nearest(1 - cs, self.ball, true);
        for side in 0..2 {
            for i in 0..self.pos[side].len() {
                let s = (side, i);
                let base = self.shape[side][i];
                let k = (i as f32) * 1.7 + side as f32 * 0.9;
                let wob = Vec2::new((t * 0.9 + k).sin() * 1.2, (t * 1.1 + k).cos() * 1.6);
                let want = if s == self.carrier {
                    self.spot
                } else if Some(s) == presser {
                    self.ball - Vec2::new(dir(side) * 3.0, 0.0)
                } else if i == 0 {
                    base + Vec2::new(shift.x * 0.12, shift.y * 0.5) + wob * 0.3
                } else {
                    let push = if side == cs { dir(side) * 5.0 } else { 0.0 };
                    base + shift + Vec2::new(push, 0.0) + wob
                };
                let speed = if s == self.carrier { 4.0 } else { 2.4 };
                let k = 1.0 - (-speed * dt).exp();
                let p = &mut self.pos[side][i];
                *p = p.lerp(want.clamp(Vec2::splat(2.0), Vec2::splat(98.0)), k);
            }
        }
        let foot = self.at(self.carrier) + Vec2::new(dir(cs) * 1.8, 1.2);
        let (target, speed) = match self.shot {
            Some((goal, delay)) if delay <= 0.0 => (goal, 7.0),
            _ => (foot, 9.0),
        };
        self.ball = self.ball.lerp(target, 1.0 - (-speed * dt).exp());
        // a bola chegou ao destino do chute: o rival repoe
        if let Some((goal, delay)) = self.shot
            && delay < -1.2
            && self.ball.distance(goal) < 3.0
        {
            self.shot = None;
            let keeper = (1 - cs, 0);
            if !self.gone.contains(&keeper) && !self.pos[keeper.0].is_empty() {
                self.carrier = keeper;
                self.spot = self.shape[keeper.0][0];
                self.pass_in = 1.0;
            }
        }
    }

    /// Recomeco no meio campo depois de um gol: quem sofreu sai jogando.
    pub fn kickoff(&mut self, conceded: usize) {
        self.pos = self.shape.clone();
        self.ball = Vec2::new(50.0, 50.0);
        self.shot = None;
        let mut alive = self.alive(conceded);
        alive.retain(|&i| i != 0);
        if let Some(&i) = alive.last() {
            self.carrier = (conceded, i);
            self.spot = Vec2::new(50.0, 50.0);
        }
        self.pass_in = 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lineup(base: u32) -> Vec<(u32, String, String)> {
        [
            "GOL", "LD", "ZAG", "ZAG", "LE", "VOL", "MC", "MEI", "PD", "CA", "PE",
        ]
        .iter()
        .enumerate()
        .map(|(i, p)| (base + i as u32, (*p).to_owned(), (i + 1).to_string()))
        .collect()
    }

    #[test]
    fn lance_leva_a_bola_ao_jogador_e_ao_gol() {
        let mut p = Pitch::new([lineup(100), lineup(200)]);
        // o 9 do mandante chuta: vira portador e a bola acaba perto do gol rival
        p.on_event("golMarcado", Some(109), None, false);
        assert_eq!(p.carrier.0, 0);
        // 1,5 s: o chute ja saiu e o goleiro ainda nao repos
        for i in 0..90 {
            p.tick(1.0 / 60.0, i as f32 / 60.0, 1.0);
        }
        assert!(p.ball.x > 90.0, "bola em {:?}", p.ball);
    }

    #[test]
    fn substituto_herda_o_disco_e_expulso_some() {
        let mut p = Pitch::new([lineup(100), lineup(200)]);
        p.on_event("substituicaoFeita", Some(205), Some(299), false);
        p.on_event("chuteDado", Some(299), None, false);
        assert_eq!(p.carrier.0, 1);
        p.on_event("cartaoVermelho", Some(103), None, true);
        assert_eq!(p.gone.len(), 1);
    }
}

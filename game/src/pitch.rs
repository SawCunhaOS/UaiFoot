//! O campo 2D da partida ao vivo: so apresentacao (FR-49, FR-64). Cada titular
//! vira um disco na celula da grade tatica que ocupa, deslocado pela postura.
//! Os lances do motor entram numa fila e sao encenados um de cada vez: antes de
//! um chute a bola chega ao autor por passes curtos entre setores vizinhos, e o
//! lugar do lance segue a funcao de quem o faz.
//!
//! Coordenadas em % do campo: x 0 = gol do mandante, 100 = gol do visitante;
//! y 0 = topo da tela. "Profundidade" `d` e o x no referencial de quem ataca:
//! 0 = proprio gol, 100 = gol rival.

use std::collections::{BTreeSet, VecDeque};

use bevy::math::Vec2;
use uaifoot_engine::dto::{PostureDto, TacticsPlayerDto};

/// `(lado, indice)` de um disco; lado 0 = mandante.
pub type Slot = (usize, usize);

/// Um titular: `cell` e `(row, col)` da grade (`row` 0 junto ao proprio gol,
/// `col` 0 a esquerda de quem ataca); `None` no goleiro.
#[derive(Clone, Debug)]
pub struct Member {
    pub id: u32,
    /// A posicao da celula (`LD`, `ZAG`, ...) ou, sem celula, a natural.
    pub pos: String,
    pub num: String,
    pub cell: Option<(u8, u8)>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Role {
    Gk,
    /// Zagueiro: na area rival so em bola parada.
    Cb,
    /// Lateral ou ala: ataca pelo proprio lado.
    Back,
    Mid,
    /// Ponta: pelo proprio lado, fechando para o meio.
    Wide,
    /// Centroavante ou segundo atacante: pelo centro.
    Fw,
}

impl Role {
    fn of(pos: &str) -> Self {
        match pos {
            "GOL" => Self::Gk,
            "ZAG" => Self::Cb,
            "LD" | "LE" | "ALA" => Self::Back,
            "VOL" | "MC" | "MEI" => Self::Mid,
            "PE" | "PD" => Self::Wide,
            _ => Self::Fw,
        }
    }

    /// 0 gol, 1 defesa, 2 meio, 3 ataque.
    const fn sector(self) -> usize {
        match self {
            Self::Gk => 0,
            Self::Cb | Self::Back => 1,
            Self::Mid => 2,
            Self::Wide | Self::Fw => 3,
        }
    }
}

/// O titular como o campo o ve: a celula e a posicao dela, se houver.
pub fn member(p: &TacticsPlayerDto) -> Member {
    Member {
        id: p.id,
        pos: p
            .slot
            .as_ref()
            .map_or_else(|| p.pos.clone(), |s| s.pos.clone()),
        num: p.shirt_number.map(|n| n.to_string()).unwrap_or_default(),
        cell: p
            .slot
            .as_ref()
            .and_then(|s| s.cell.as_ref())
            .map(|c| (c.row, c.col)),
    }
}

/// Quanto a postura empurra o bloco, em % do campo.
pub const fn posture_shift(p: &PostureDto) -> f32 {
    match p {
        PostureDto::Retranca => -8.0,
        PostureDto::Defensiva => -4.0,
        PostureDto::Equilibrada => 0.0,
        PostureDto::Ofensiva => 4.0,
        PostureDto::TudoAoAtaque => 8.0,
    }
}

/// x no referencial do lado: `d` 0 = proprio gol, 100 = gol rival.
fn depth(side: usize, d: f32) -> f32 {
    if side == 0 { d } else { 100.0 - d }
}

/// Direcao de ataque do lado: +1 mandante, -1 visitante.
fn dir(side: usize) -> f32 {
    if side == 0 { 1.0 } else { -1.0 }
}

/// Como uma tela espalha a formacao no campo, em %: `x` e a faixa (0 = a
/// esquerda de quem ataca), `y` a profundidade (0 = o proprio gol). A grade
/// do pack (`row` 0 junto ao gol, `col` 0 a esquerda) vira linhas e
/// corredores igualmente espacados entre os limites.
#[derive(Clone, Copy, Debug)]
pub struct Spread {
    /// Profundidade do goleiro.
    pub keeper: f32,
    /// Profundidade da linha 0 e da ultima linha da grade.
    pub rows: (f32, f32),
    /// Faixa da coluna 0 e da ultima coluna.
    pub lanes: (f32, f32),
}

/// Campo em pe da Tatica e da substituicao, como o `pitch_v` do prototipo
/// (`gerador/screens.py`, tela 08): goleiro a 0,9 da altura, defesa perto de
/// 0,73, ataque a 0,2 e pontas a 0,15/0,85. Corredores de 17,5%: dois nomes
/// vizinhos (80 px) cabem lado a lado no campo de 470 px.
pub const TACTICS: Spread = Spread {
    keeper: 10.0,
    rows: (14.0, 80.0),
    lanes: (15.0, 85.0),
};

/// Campo deitado ao vivo, cada time no seu bloco, como o `live_base` do
/// prototipo (tela 26): goleiro a 0,06, defesa perto de 0,2, ataque perto de
/// 0,62 e corredores entre 0,2 e 0,8.
pub const LIVE: Spread = Spread {
    keeper: 5.0,
    rows: (12.0, 64.0),
    lanes: (20.0, 80.0),
};

impl Spread {
    /// `(faixa, profundidade)` da celula `(row, col)` numa grade `(linhas,
    /// colunas)`; `None` e o gol.
    pub fn spot(&self, cell: Option<(u8, u8)>, grid: (u8, u8)) -> Vec2 {
        match cell {
            Some((r, c)) => self.at(f32::from(r), f32::from(c), grid),
            None => Vec2::new(50.0, self.keeper),
        }
    }

    /// Como [`Spread::spot`], com linha e coluna fracionarias.
    fn at(&self, row: f32, col: f32, grid: (u8, u8)) -> Vec2 {
        let t = |i: f32, n: u8, (a, b): (f32, f32)| {
            if n <= 1 {
                (a + b) / 2.0
            } else {
                a + i.min(f32::from(n - 1)) * (b - a) / f32::from(n - 1)
            }
        };
        Vec2::new(t(col, grid.1, self.lanes), t(row, grid.0, self.rows))
    }
}

/// Altura sobre largura do campo ao vivo do prototipo (720 x 410 px).
pub const ASPECT: f32 = 410.0 / 720.0;

/// Distancia minima entre dois discos do mesmo time, em % da largura: 4% de
/// 720 px = 29 px, acima do disco de 26 px.
const GAP: f32 = 4.0;

/// A grande area: `d` ate 15, `y` entre 22 e 78 (como desenhada na tela).
const AREA_D: f32 = 15.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Goal,
    Shot,
    Penalty,
    Corner,
    Offside,
    Save,
    Tackle,
    Foul,
    Throw,
}

#[derive(Clone, Copy, Debug)]
struct Act {
    kind: Kind,
    slot: Slot,
    assist: Option<Slot>,
}

pub struct Pitch {
    ids: [Vec<u32>; 2],
    role: [Vec<Role>; 2],
    /// A celula de cada disco, ja espelhada para o visitante e com a postura.
    shape: [Vec<Vec2>; 2],
    grid: (u8, u8),
    posture: [f32; 2],
    pub pos: [Vec<Vec2>; 2],
    pub label: [Vec<String>; 2],
    pub gone: BTreeSet<Slot>,
    /// Quem tem amarelo (o disco mostra o cartao).
    pub booked: BTreeSet<Slot>,
    pub carrier: Slot,
    /// Para onde o portador corre.
    spot: Vec2,
    pub ball: Vec2,
    /// Lances do motor ainda nao encenados.
    pending: VecDeque<Act>,
    /// Passes do lance em curso: quem recebe e onde.
    plan: VecDeque<(Slot, Vec2)>,
    step: f32,
    step_in: f32,
    /// Chute do lance em curso: destino da bola e quanto falta para ela sair do pe.
    shot: Option<(Vec2, f32)>,
    /// O ultimo chute: o escanteio sai do lado dele.
    last_shot_y: Option<f32>,
    /// Bola parada (escanteio, penalti, lateral, falta): a bola espera ali.
    dead: Option<Vec2>,
    /// Escanteio ou penalti armado: o proximo chute sai sem troca de passes.
    set_piece: bool,
    pass_in: f32,
    rolls: u32,
}

impl Pitch {
    /// `teams[lado]`: os titulares; `grid`: `(linhas, colunas)` da grade tatica.
    pub fn new(teams: [Vec<Member>; 2], grid: (u8, u8)) -> Self {
        let mut p = Self {
            ids: [Vec::new(), Vec::new()],
            role: [Vec::new(), Vec::new()],
            shape: [Vec::new(), Vec::new()],
            grid: (grid.0.max(2), grid.1.max(1)),
            posture: [0.0; 2],
            pos: [Vec::new(), Vec::new()],
            label: [Vec::new(), Vec::new()],
            gone: BTreeSet::new(),
            booked: BTreeSet::new(),
            carrier: (0, 0),
            spot: Vec2::splat(50.0),
            ball: Vec2::splat(50.0),
            pending: VecDeque::new(),
            plan: VecDeque::new(),
            step: 0.3,
            step_in: 0.0,
            shot: None,
            last_shot_y: None,
            dead: None,
            set_piece: false,
            pass_in: 0.8,
            rolls: 7,
        };
        for (side, mut team) in teams.into_iter().enumerate() {
            // goleiro primeiro: a tela pinta o disco 0 de outra cor
            team.sort_by_key(|m| (Role::of(&m.pos) != Role::Gk, m.cell, m.id));
            for m in team {
                p.ids[side].push(m.id);
                p.role[side].push(Role::of(&m.pos));
                p.label[side].push(m.num);
                p.shape[side].push(Vec2::ZERO);
                p.place(side, p.ids[side].len() - 1, m.cell, &m.pos);
            }
        }
        p.pos = p.shape.clone();
        p.kickoff(0);
        p
    }

    /// Reposiciona um lado pela escalacao e postura de agora (troca, formacao
    /// ou postura mudadas ao vivo).
    pub fn set_team(&mut self, side: usize, team: &[Member], posture: f32) {
        self.posture[side] = posture;
        for m in team {
            let i = match self.ids[side].iter().position(|&id| id == m.id) {
                Some(i) => i,
                // quem entrou fica com o disco de quem ja nao esta na lista
                None => match (0..self.ids[side].len()).find(|&i| {
                    !self.gone.contains(&(side, i))
                        && !team.iter().any(|t| t.id == self.ids[side][i])
                }) {
                    Some(i) => i,
                    None => continue,
                },
            };
            self.ids[side][i] = m.id;
            self.role[side][i] = Role::of(&m.pos);
            if !m.num.is_empty() {
                self.label[side][i].clone_from(&m.num);
            }
            self.place(side, i, m.cell, &m.pos);
        }
    }

    /// O lugar de base do disco: a celula espalhada por [`LIVE`], mais a postura.
    fn place(&mut self, side: usize, i: usize, cell: Option<(u8, u8)>, pos: &str) {
        let (rows, cols) = (f32::from(self.grid.0), f32::from(self.grid.1));
        let role = self.role[side][i];
        let v = if role == Role::Gk {
            LIVE.spot(None, self.grid)
        } else {
            // sem celula: a linha do setor e o corredor da posicao
            let (row, col) = cell.map_or_else(
                || {
                    let row = [0.0, 1.0, (rows - 1.0) / 2.0, rows - 1.0][role.sector()];
                    let col = match pos {
                        "LE" | "PE" => 0.0,
                        "LD" | "PD" => cols - 1.0,
                        _ => (cols - 1.0) / 2.0,
                    };
                    (row, col)
                },
                |(r, c)| (f32::from(r), f32::from(c)),
            );
            let v = LIVE.at(row, col, self.grid);
            Vec2::new(v.x, v.y + self.posture[side])
        };
        // a esquerda de quem ataca para a direita e o alto da tela
        let lane = if side == 0 { v.x } else { 100.0 - v.x };
        self.shape[side][i] = Vec2::new(depth(side, v.y), lane);
    }

    pub fn is_keeper(&self, s: Slot) -> bool {
        self.role_of(s) == Some(Role::Gk)
    }

    fn role_of(&self, s: Slot) -> Option<Role> {
        self.role[s.0].get(s.1).copied()
    }

    fn sector_of(&self, s: Slot) -> usize {
        self.role_of(s).map_or(2, Role::sector)
    }

    fn slot_of(&self, id: u32) -> Option<Slot> {
        (0..2).find_map(|side| {
            self.ids[side]
                .iter()
                .position(|&x| x == id)
                .map(|i| (side, i))
        })
    }

    fn roll(&mut self, n: u32) -> u32 {
        // LCG de apresentacao; nada aqui afeta o resultado
        self.rolls = self.rolls.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.rolls >> 16) % n.max(1)
    }

    fn at(&self, s: Slot) -> Vec2 {
        self.pos[s.0].get(s.1).copied().unwrap_or(self.ball)
    }

    /// Profundidade de um ponto para quem ataca pelo lado.
    fn d_of(side: usize, p: Vec2) -> f32 {
        if side == 0 { p.x } else { 100.0 - p.x }
    }

    /// Um lance narrado pelo motor.
    pub fn on_event(
        &mut self,
        kind: &str,
        player: Option<u32>,
        other: Option<u32>,
        sent_off: bool,
    ) {
        let slot = player.and_then(|id| self.slot_of(id));
        if kind == "substituicaoFeita" {
            if let (Some(s), Some(entra)) = (slot, other) {
                self.ids[s.0][s.1] = entra;
                self.booked.remove(&s);
            }
            return;
        }
        let Some(s) = slot else { return };
        if kind == "cartaoAmarelo" {
            self.booked.insert(s);
            return;
        }
        if sent_off || kind == "cartaoVermelho" {
            // o expulso sai do campo na hora e de todo lance que viria
            self.gone.insert(s);
            self.plan.retain(|(p, _)| *p != s);
            self.pending.retain(|a| a.slot != s);
            if self.carrier == s {
                self.give_to_rival(s.0);
            }
            return;
        }
        let kind = match kind {
            "golMarcado" => Kind::Goal,
            "chuteDado" => Kind::Shot,
            "penaltiMarcado" => Kind::Penalty,
            "escanteioConquistado" => Kind::Corner,
            "impedimentoMarcado" => Kind::Offside,
            "defesaDificilFeita" => Kind::Save,
            "desarmeFeito" => Kind::Tackle,
            "faltaCometida" => Kind::Foul,
            "lateralRevertido" => Kind::Throw,
            _ => return,
        };
        let assist = other
            .and_then(|id| self.slot_of(id))
            .filter(|a| a.0 == s.0 && *a != s);
        if kind == Kind::Goal {
            // o gol vem logo: o chute do mesmo autor vira ele, o resto cai
            self.pending
                .retain(|a| a.kind == Kind::Penalty && a.slot == s);
            self.plan.clear();
            self.shot = None;
        }
        if self.pending.len() > 4 {
            self.pending.pop_front();
        }
        self.pending.push_back(Act {
            kind,
            slot: s,
            assist,
        });
    }

    fn alive(&self, side: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.pos[side].len()).filter(move |&i| !self.gone.contains(&(side, i)))
    }

    fn nearest(&self, side: usize, p: Vec2, ok: impl Fn(Role) -> bool) -> Option<Slot> {
        self.alive(side)
            .filter(|&i| ok(self.role[side][i]))
            .min_by(|&a, &b| {
                let da = self.pos[side][a].distance_squared(p);
                let db = self.pos[side][b].distance_squared(p);
                da.total_cmp(&db)
            })
            .map(|i| (side, i))
    }

    fn give_to_rival(&mut self, side: usize) {
        if let Some(s) = self.nearest(1 - side, self.ball, |r| r != Role::Gk) {
            self.carrier = s;
            self.spot = self.at(s);
        }
    }

    /// Onde a funcao do jogador finaliza, no referencial do campo.
    fn finish_spot(&mut self, s: Slot) -> Vec2 {
        let (side, i) = s;
        let lane = self.shape[side][i].y;
        let top = lane < 50.0;
        let flank = |near: f32, r: f32| if top { near + r } else { 100.0 - near - r };
        let (d, y) = match self.role[side][i] {
            // goleiro nunca sai da area em jogada
            Role::Gk => (10.0, 50.0),
            Role::Back => (81.0 + self.roll(3) as f32, flank(23.0, self.roll(5) as f32)),
            Role::Wide => (84.0 + self.roll(4) as f32, flank(28.0, self.roll(6) as f32)),
            Role::Mid => (77.0 + self.roll(6) as f32, 36.0 + self.roll(28) as f32),
            Role::Fw => (86.0 + self.roll(6) as f32, 40.0 + self.roll(20) as f32),
            Role::Cb => (89.0 + self.roll(4) as f32, 42.0 + self.roll(16) as f32),
        };
        Vec2::new(depth(side, d), y)
    }

    /// A bandeirinha de escanteio do lado `top` para quem ataca por `side`.
    fn flag(side: usize, top: bool) -> Vec2 {
        Vec2::new(depth(side, 99.5), if top { 1.0 } else { 99.0 })
    }

    /// A troca de passes ate o autor `k`: setores vizinhos, cada passe para o
    /// companheiro mais proximo do proximo receptor.
    fn chain(&mut self, k: Slot, assist: Option<Slot>) -> Vec<(Slot, Vec2)> {
        let side = k.0;
        let finish = self.finish_spot(k);
        if self.set_piece {
            self.set_piece = false;
            return vec![(
                k,
                if self.role_of(k) == Some(Role::Cb) {
                    finish
                } else {
                    self.at(k)
                },
            )];
        }
        if self.role_of(k) == Some(Role::Cb) {
            // zagueiro na area so em bola parada: escanteio e cruzamento
            let top = self.shape[side][k.1].y < 50.0;
            let flag = Self::flag(side, top);
            let taker = assist
                .filter(|a| !matches!(self.role_of(*a), Some(Role::Gk | Role::Cb)))
                .or_else(|| self.nearest(side, flag, |r| !matches!(r, Role::Gk | Role::Cb)));
            return match taker {
                Some(t) => vec![(t, flag), (k, finish)],
                None => vec![(k, finish)],
            };
        }
        let mut chain = vec![(k, finish)];
        if let Some(a) = assist.filter(|a| !self.gone.contains(a)) {
            let feed = self.feed_spot(a, finish);
            chain.insert(0, (a, feed));
        }
        while chain.len() < 3 {
            let next = chain[0].0;
            let (ns, np) = (self.sector_of(next), chain[0].1);
            let pick = self
                .alive(side)
                .map(|i| (side, i))
                .filter(|c| !chain.iter().any(|(s, _)| s == c))
                .filter(|&c| {
                    let cs = self.sector_of(c);
                    cs >= 1 && (cs == ns || cs + 1 == ns)
                })
                // um setor abaixo primeiro, depois o mais perto
                .min_by(|&a, &b| {
                    let ka = (self.sector_of(a) == ns, self.at(a).distance_squared(np));
                    let kb = (self.sector_of(b) == ns, self.at(b).distance_squared(np));
                    ka.0.cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
                });
            let Some(c) = pick else { break };
            let base = self.shape[side][c.1];
            let d = (Self::d_of(side, base) + 14.0).min(74.0);
            chain.insert(0, (c, Vec2::new(depth(side, d), base.y)));
        }
        chain
    }

    /// De onde o garcom serve o autor: pelo lado, da linha de fundo; pelo meio,
    /// da meia-lua.
    fn feed_spot(&mut self, a: Slot, finish: Vec2) -> Vec2 {
        let side = a.0;
        let lane = self.shape[side][a.1].y;
        match self.role_of(a) {
            Some(Role::Back | Role::Wide) => {
                Vec2::new(depth(side, 88.0), if lane < 50.0 { 12.0 } else { 88.0 })
            }
            _ => {
                let d = (Self::d_of(side, finish) - 8.0).min(80.0);
                Vec2::new(depth(side, d), 50.0 + (lane - 50.0) * 0.5)
            }
        }
    }

    /// Encena o proximo lance da fila.
    fn start(&mut self, act: Act) {
        let s = act.slot;
        let side = s.0;
        self.plan.clear();
        self.shot = None;
        self.dead = None;
        match act.kind {
            Kind::Goal | Kind::Shot => {
                let chain = self.chain(s, act.assist);
                let origin = chain.last().map_or(self.ball, |c| c.1);
                self.step = if act.kind == Kind::Goal {
                    0.3
                } else {
                    self.step
                };
                self.plan.extend(chain);
                let goal = if act.kind == Kind::Goal {
                    Vec2::new(depth(side, 101.0), 46.0 + self.roll(8) as f32)
                } else {
                    // pra fora ou na mao do goleiro, do lado de onde saiu
                    Vec2::new(
                        depth(side, 100.0),
                        if origin.y < 50.0 { 41.0 } else { 59.0 },
                    )
                };
                self.last_shot_y = Some(goal.y);
                self.shot = Some((goal, 0.35));
            }
            Kind::Penalty => {
                let mark = Vec2::new(depth(side, 89.0), 50.0);
                self.set_piece = true;
                self.dead = Some(mark);
                self.plan.push_back((s, mark));
            }
            Kind::Corner => {
                // do lado por onde a bola saiu
                let y = self.last_shot_y.take().unwrap_or(self.ball.y);
                let flag = Self::flag(side, y < 50.0);
                let taker = self
                    .nearest(side, flag, |r| !matches!(r, Role::Gk | Role::Cb))
                    .unwrap_or(s);
                self.set_piece = true;
                self.dead = Some(flag);
                self.plan.push_back((taker, flag));
            }
            Kind::Offside => {
                // um passo alem do penultimo defensor rival
                let mut line: Vec<f32> = self
                    .alive(1 - side)
                    .map(|i| Self::d_of(side, self.pos[1 - side][i]))
                    .collect();
                line.sort_by(|a, b| b.total_cmp(a));
                let d = line.get(1).copied().unwrap_or(70.0) + 2.0;
                let spot = Vec2::new(depth(side, d.clamp(52.0, 90.0)), self.shape[side][s.1].y);
                self.plan.push_back((s, spot));
                // tiro livre indireto do rival, de onde estava o impedido
                if let Some(r) = self.nearest(1 - side, spot, |r| r != Role::Gk) {
                    self.plan.push_back((r, spot));
                }
            }
            Kind::Save => {
                let y = 45.0 + self.roll(10) as f32;
                self.plan.push_back((s, Vec2::new(depth(side, 4.0), y)));
            }
            Kind::Tackle => self.plan.push_back((s, self.ball)),
            Kind::Foul => {
                // o lance e de quem fez a falta: o rival cobra dali
                if let Some(r) = self.nearest(1 - side, self.ball, |r| r != Role::Gk) {
                    self.dead = Some(self.ball);
                    self.plan.push_back((r, self.ball));
                }
            }
            Kind::Throw => {
                let edge = Vec2::new(self.ball.x, if self.ball.y < 50.0 { 1.0 } else { 99.0 });
                let t = self.nearest(side, edge, |r| r != Role::Gk).unwrap_or(s);
                self.dead = Some(edge);
                self.plan.push_back((t, edge));
            }
        }
        self.step_in = 0.0;
    }

    /// Passe entre os lances: para um companheiro proximo do mesmo setor ou
    /// de um vizinho; as vezes o rival intercepta.
    fn next_pass(&mut self) {
        let (side, _) = self.carrier;
        self.set_piece = false;
        self.dead = None;
        if self.roll(5) == 0 {
            self.give_to_rival(side);
            return;
        }
        let here = self.at(self.carrier);
        let cs = self.sector_of(self.carrier);
        let me = self.carrier;
        let mut options: Vec<(f32, usize)> = self
            .alive(side)
            .filter(|&i| (side, i) != me)
            .filter(|&i| {
                let s = self.role[side][i].sector();
                // so a defesa recua para o goleiro
                s.abs_diff(cs) <= 1 && (s > 0 || cs == 1)
            })
            .map(|i| {
                let p = self.pos[side][i];
                // a frente pesa menos: o time procura avancar
                let back = ((here.x - p.x) * dir(side)).max(0.0);
                (p.distance(here) + back, i)
            })
            .collect();
        options.sort_by(|a, b| a.0.total_cmp(&b.0));
        options.truncate(3);
        if options.is_empty() {
            return;
        }
        let pick = options[self.roll(options.len() as u32) as usize].1;
        self.carrier = (side, pick);
        let p = self.at(self.carrier);
        self.spot = Vec2::new(p.x + dir(side) * 6.0, p.y);
    }

    /// O goleiro em jogada fica na propria area.
    fn keep_in_area(&self, s: Slot, p: Vec2) -> Vec2 {
        if !self.is_keeper(s) {
            return p;
        }
        let d = Self::d_of(s.0, p).clamp(1.0, AREA_D - 1.0);
        Vec2::new(depth(s.0, d), p.y.clamp(24.0, 76.0))
    }

    /// Avanca a animacao `dt` segundos; `pass_every` e o ritmo dos passes.
    pub fn tick(&mut self, dt: f32, t: f32, pass_every: f32) {
        if !self.plan.is_empty() {
            self.step_in -= dt;
            if self.step_in <= 0.0
                && let Some((s, spot)) = self.plan.pop_front()
            {
                if self.dead != Some(spot) {
                    self.dead = None;
                }
                self.carrier = s;
                self.spot = spot;
                self.step_in = self.step;
                self.pass_in = pass_every;
            }
        } else if self.shot.is_some() {
            // o chute sai quando o autor chega ao lugar do lance
            let near = self.at(self.carrier).distance(self.spot) < 2.5;
            if let Some((_, delay)) = &mut self.shot {
                *delay -= if near { dt } else { dt * 0.25 };
            }
        } else if let Some(act) = self.pending.pop_front() {
            self.step = (pass_every * 0.5).clamp(0.12, 0.3);
            self.start(act);
        } else {
            self.pass_in -= dt;
            if self.pass_in <= 0.0 {
                self.next_pass();
                self.pass_in = pass_every * (0.7 + self.roll(8) as f32 * 0.1);
            }
            // portador conduz para frente, sem entrar na area sem lance
            let cs = self.carrier.0;
            let d = (Self::d_of(cs, self.spot) + dt * 3.0).min(80.0);
            self.spot.x = depth(cs, d);
        }
        let cs = self.carrier.0;
        let shift = Vec2::new((self.ball.x - 50.0) * 0.35, (self.ball.y - 50.0) * 0.22);
        let presser = self.nearest(1 - cs, self.ball, |r| r != Role::Gk);
        for side in 0..2 {
            for i in 0..self.pos[side].len() {
                let s = (side, i);
                let base = self.shape[side][i];
                let k = (i as f32) * 1.7 + side as f32 * 0.9;
                let wob = Vec2::new((t * 0.9 + k).sin() * 1.2, (t * 1.1 + k).cos() * 1.6);
                let planned = self.plan.iter().find(|(p, _)| *p == s).map(|(_, v)| *v);
                let want = if s == self.carrier {
                    self.spot
                } else if let Some(v) = planned {
                    v
                } else if Some(s) == presser {
                    self.ball - Vec2::new(dir(side) * 3.0, 0.0)
                } else if self.is_keeper(s) {
                    base + Vec2::new(shift.x * 0.12, shift.y * 0.5) + wob * 0.3
                } else {
                    let push = if side == cs { dir(side) * 5.0 } else { 0.0 };
                    let p = base + shift + Vec2::new(push, 0.0) + wob;
                    // sem lance, ninguem fica alem da marca do penalti
                    let d = Self::d_of(side, p).clamp(6.0, 88.0);
                    Vec2::new(depth(side, d), p.y)
                };
                let want = self.keep_in_area(s, want);
                let speed = if s == self.carrier { 4.0 } else { 2.4 };
                let k = 1.0 - (-speed * dt).exp();
                let p = &mut self.pos[side][i];
                *p = p.lerp(want.clamp(Vec2::splat(1.0), Vec2::splat(99.0)), k);
            }
        }
        self.separate();
        for side in 0..2 {
            for i in 0..self.pos[side].len() {
                self.pos[side][i] = self.keep_in_area((side, i), self.pos[side][i]);
            }
        }
        let foot = self.at(self.carrier) + Vec2::new(dir(cs) * 1.8, 1.2);
        let (target, speed) = match self.shot {
            Some((goal, delay)) if delay <= 0.0 && self.plan.is_empty() => (goal, 7.0),
            _ => (self.dead.unwrap_or(foot), 9.0),
        };
        self.ball = self.ball.lerp(target, 1.0 - (-speed * dt).exp());
        // a bola chegou ao destino do chute: o goleiro rival repoe; no gol ela
        // fica na rede ate a saida no meio
        if let Some((goal, delay)) = self.shot
            && (0.0..=100.0).contains(&goal.x)
            && delay < -1.2
            && self.ball.distance(goal) < 3.0
        {
            self.shot = None;
            if let Some(gk) = self.nearest(1 - cs, goal, |r| r == Role::Gk) {
                self.carrier = gk;
                self.spot = self.shape[gk.0][gk.1];
                self.pass_in = 1.0;
            }
        }
    }

    /// Anti-sobreposicao: discos do mesmo time a menos de [`GAP`] se afastam.
    /// A distancia e medida em px do campo de referencia ([`ASPECT`]): 1% da
    /// altura vale menos que 1% da largura.
    fn separate(&mut self) {
        let scale = Vec2::new(1.0, ASPECT);
        for side in 0..2 {
            let n = self.pos[side].len();
            for a in 0..n {
                for b in a + 1..n {
                    let delta = (self.pos[side][b] - self.pos[side][a]) * scale;
                    let dist = delta.length();
                    if dist >= GAP {
                        continue;
                    }
                    let away = if dist > 1e-3 { delta / dist } else { Vec2::Y };
                    let push = away * (GAP - dist) * 0.5 / scale;
                    // o portador manda: so o outro sai
                    if (side, a) == self.carrier {
                        self.pos[side][b] += push * 2.0;
                    } else if (side, b) == self.carrier {
                        self.pos[side][a] -= push * 2.0;
                    } else {
                        self.pos[side][a] -= push;
                        self.pos[side][b] += push;
                    }
                }
            }
        }
    }

    /// Saida de bola no meio campo (inicio ou depois de um gol): todos no
    /// proprio campo e quem sofreu o gol sai jogando.
    pub fn kickoff(&mut self, conceded: usize) {
        for side in 0..2 {
            for i in 0..self.pos[side].len() {
                let b = self.shape[side][i];
                let d = Self::d_of(side, b).min(46.0);
                self.pos[side][i] = Vec2::new(depth(side, d), b.y);
            }
        }
        self.ball = Vec2::splat(50.0);
        self.shot = None;
        self.plan.clear();
        self.pending.clear();
        self.set_piece = false;
        self.dead = None;
        self.last_shot_y = None;
        // o atacante mais centralizado
        let kicker = self
            .alive(conceded)
            .filter(|&i| self.role[conceded][i] != Role::Gk)
            .max_by(|&a, &b| {
                let k = |i: usize| {
                    let p = self.shape[conceded][i];
                    Self::d_of(conceded, p) - (p.y - 50.0).abs()
                };
                k(a).total_cmp(&k(b))
            });
        if let Some(i) = kicker {
            self.carrier = (conceded, i);
            self.spot = Vec2::new(depth(conceded, 49.0), 50.0);
            self.pos[conceded][i] = self.spot;
        }
        self.pass_in = 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// 4-3-3 da grade do pack (`row`, `col`).
    const F433: [(&str, (u8, u8)); 10] = [
        ("ZAG", (1, 1)),
        ("ZAG", (1, 3)),
        ("LD", (1, 4)),
        ("LE", (1, 0)),
        ("VOL", (2, 2)),
        ("MC", (3, 1)),
        ("MEI", (4, 2)),
        ("PD", (5, 4)),
        ("PE", (5, 0)),
        ("CA", (5, 2)),
    ];

    /// 4-4-2.
    const F442: [(&str, (u8, u8)); 10] = [
        ("ZAG", (1, 1)),
        ("ZAG", (1, 3)),
        ("LD", (1, 4)),
        ("LE", (1, 0)),
        ("ALA", (3, 0)),
        ("MC", (3, 1)),
        ("MC", (3, 3)),
        ("ALA", (3, 4)),
        ("CA", (5, 1)),
        ("CA", (5, 3)),
    ];

    fn team(base: u32, f: &[(&str, (u8, u8))]) -> Vec<Member> {
        let mut v = vec![Member {
            id: base,
            pos: "GOL".into(),
            num: "1".into(),
            cell: None,
        }];
        v.extend(f.iter().enumerate().map(|(i, (p, c))| Member {
            id: base + 1 + i as u32,
            pos: (*p).into(),
            num: (i + 2).to_string(),
            cell: Some(*c),
        }));
        v
    }

    fn pitch() -> Pitch {
        Pitch::new([team(100, &F433), team(200, &F433)], (6, 5))
    }

    fn run(p: &mut Pitch, secs: f32) {
        for i in 0..(secs / DT) as usize {
            p.tick(DT, i as f32 * DT, 1.0);
        }
    }

    /// Encena o lance e devolve de onde o chute saiu e os receptores.
    fn shot_from(p: &mut Pitch) -> (Vec2, Vec<Slot>) {
        let mut chain = Vec::new();
        for i in 0..600 {
            if chain.last() != Some(&p.carrier) {
                chain.push(p.carrier);
            }
            if let Some((_, d)) = p.shot
                && d <= 0.0
                && p.plan.is_empty()
            {
                return (p.spot, chain);
            }
            p.tick(DT, i as f32 * DT, 1.0);
        }
        panic!("o chute nao saiu");
    }

    fn slot(p: &Pitch, id: u32) -> Slot {
        p.slot_of(id).unwrap()
    }

    #[test]
    fn discos_seguem_a_formacao_e_a_postura() {
        let p = Pitch::new([team(100, &F433), team(200, &F442)], (6, 5));
        // mandante: LD embaixo (direita de quem ataca para a direita), na defesa
        let ld = p.shape[0][slot(&p, 103).1];
        assert!(ld.y >= 79.0 && ld.x < 30.0, "{ld:?}");
        // o CA do 4-3-3 no centro, a frente do meio
        let ca = p.shape[0][slot(&p, 110).1];
        assert!((ca.y - 50.0).abs() < 1.0 && ca.x > 55.0, "{ca:?}");
        // visitante espelhado: o LD dele fica em cima, perto do gol da direita
        let ld2 = p.shape[1][slot(&p, 203).1];
        assert!(ld2.y <= 21.0 && ld2.x > 70.0, "{ld2:?}");
        // 4-4-2: dois centroavantes fora do corredor central
        for id in [209, 210] {
            let y = p.shape[1][slot(&p, id).1].y;
            assert!((y - 50.0).abs() > 10.0, "{y}");
        }
        // a postura ofensiva adianta o bloco
        let mut q = pitch();
        let antes = q.shape[0][slot(&q, 101).1].x;
        q.set_team(0, &team(100, &F433), posture_shift(&PostureDto::Ofensiva));
        assert!(q.shape[0][slot(&q, 101).1].x > antes + 3.0);
    }

    #[test]
    fn troca_de_formacao_ao_vivo_reposiciona() {
        let mut p = pitch();
        let antes = p.shape[0][slot(&p, 105).1];
        p.set_team(0, &team(100, &F442), 0.0);
        // o 105 era VOL no 4-3-3 e virou ALA esquerdo
        let depois = p.shape[0][slot(&p, 105).1];
        assert!(
            depois.y <= 21.0 && antes.y > 40.0,
            "{antes:?} -> {depois:?}"
        );
        assert_eq!(p.role[0][slot(&p, 105).1], Role::Back);
    }

    #[test]
    fn nenhum_lateral_finaliza_pelo_corredor_central() {
        for seed in 0..40 {
            for (side, id) in [(0, 103), (0, 104), (1, 203), (1, 204)] {
                let mut p = pitch();
                p.rolls = seed;
                p.on_event("chuteDado", Some(id), None, false);
                let (from, _) = shot_from(&mut p);
                assert!((from.y - 50.0).abs() > 18.0, "lateral no meio: {from:?}");
                let d = Pitch::d_of(side, from);
                assert!((78.0..=86.0).contains(&d), "fora da entrada da area: {d}");
                // e do proprio lado
                let lane = p.shape[side][slot(&p, id).1].y;
                assert_eq!(from.y < 50.0, lane < 50.0);
            }
        }
    }

    #[test]
    fn atacante_finaliza_pelo_centro_apos_passes_entre_setores_vizinhos() {
        for seed in 0..20 {
            let mut p = pitch();
            p.rolls = seed;
            p.on_event("golMarcado", Some(110), Some(107), false);
            let (from, chain) = shot_from(&mut p);
            assert!((from.y - 50.0).abs() < 12.0 && from.x > 84.0, "{from:?}");
            // o primeiro e quem tinha a bola antes do lance
            let chain: Vec<_> = chain.into_iter().skip(1).filter(|s| s.0 == 0).collect();
            assert!(chain.len() >= 3, "{chain:?}");
            assert_eq!(chain[chain.len() - 2], slot(&p, 107), "o garcom passa");
            for w in chain.windows(2) {
                assert!(
                    p.sector_of(w[0]).abs_diff(p.sector_of(w[1])) <= 1,
                    "{chain:?}"
                );
            }
            run(&mut p, 2.0);
            assert!(p.ball.x > 99.0, "bola em {:?}", p.ball);
        }
    }

    #[test]
    fn zagueiro_so_finaliza_na_area_de_bola_parada() {
        let mut p = pitch();
        p.on_event("chuteDado", Some(101), None, false);
        let (from, chain) = shot_from(&mut p);
        assert!(from.x > 88.0 && (from.y - 50.0).abs() < 10.0, "{from:?}");
        // a bola veio da bandeirinha
        let taker = chain[chain.len() - 2];
        assert_ne!(p.role_of(taker), Some(Role::Cb));
        assert!(p.plan.is_empty());
    }

    #[test]
    fn goleiro_nunca_sai_da_area() {
        let mut p = pitch();
        p.on_event("defesaDificilFeita", Some(200), None, false);
        for i in 0..3600 {
            p.tick(DT, i as f32 * DT, 0.5);
            for (side, team) in p.pos.iter().enumerate() {
                let gk = team[0];
                assert!(Pitch::d_of(side, gk) <= AREA_D + 0.5, "{gk:?}");
            }
        }
    }

    #[test]
    fn regras_visiveis_no_lugar_certo() {
        // escanteio do lado do chute
        let mut p = pitch();
        p.on_event("chuteDado", Some(109), None, false);
        p.on_event("escanteioConquistado", Some(109), None, false);
        shot_from(&mut p);
        let y = p.shot.unwrap().0.y;
        for i in 0..600 {
            if p.pending.is_empty() && p.plan.is_empty() && p.shot.is_none() {
                break;
            }
            p.tick(DT, i as f32 * DT, 1.0);
        }
        run(&mut p, 0.6);
        assert!(
            p.ball.x > 95.0 && (p.ball.y < 5.0) == (y < 50.0),
            "{:?}",
            p.ball
        );

        // impedimento perto do penultimo defensor
        let mut p = pitch();
        run(&mut p, 1.0);
        let mut line: Vec<f32> = p.pos[1].iter().map(|v| v.x).collect();
        line.sort_by(|a, b| b.total_cmp(a));
        p.on_event("impedimentoMarcado", Some(110), None, false);
        p.tick(DT, 0.0, 1.0);
        p.tick(DT, 0.0, 1.0);
        assert!((p.spot.x - (line[1] + 2.0).clamp(52.0, 90.0)).abs() < 1.0);

        // lateral na linha lateral mais proxima
        let mut p = pitch();
        p.ball = Vec2::new(40.0, 80.0);
        p.on_event("lateralRevertido", Some(105), None, false);
        p.tick(DT, 0.0, 1.0);
        p.tick(DT, 0.0, 1.0);
        assert_eq!(p.spot.y, 99.0);
    }

    #[test]
    fn saida_no_meio_depois_do_gol() {
        let mut p = pitch();
        p.on_event("golMarcado", Some(110), None, false);
        run(&mut p, 2.0);
        p.kickoff(1);
        assert_eq!(p.ball, Vec2::splat(50.0));
        assert_eq!(p.carrier.0, 1);
        assert_eq!(p.role_of(p.carrier), Some(Role::Fw));
        for v in &p.pos[0] {
            assert!(v.x <= 50.0, "{v:?}");
        }
        for v in &p.pos[1] {
            assert!(v.x >= 50.0, "{v:?}");
        }
    }

    #[test]
    fn substituto_herda_o_disco_e_expulso_some() {
        let mut p = pitch();
        p.on_event("substituicaoFeita", Some(205), Some(299), false);
        p.on_event("chuteDado", Some(299), None, false);
        run(&mut p, 0.1);
        assert_eq!(p.carrier.0, 1);
        p.on_event("cartaoVermelho", Some(103), None, true);
        assert_eq!(p.gone.len(), 1);
        // na sincronia ao vivo o 299 segue no mesmo disco
        let s = slot(&p, 299);
        let mut t = team(200, &F433);
        t[5].id = 299;
        p.set_team(1, &t, 0.0);
        assert_eq!(slot(&p, 299), s);
    }

    /// Cada formacao do pack de exemplo, como a grade a ve: `(posicao,
    /// (row, col))` dos 10 de linha, mais o tamanho da grade.
    fn pack_formations() -> Vec<(String, Vec<(String, (u8, u8))>, (u8, u8))> {
        let c = crate::career::Career::new(1, "campo").unwrap();
        let w = &c.session.sim_state().world;
        let mut out = Vec::new();
        for rs in w.regras.values() {
            let t = &rs.tatica;
            let grid = (t.grade.len() as u8, t.grade[0].len() as u8);
            for f in &t.formacoes {
                let cells = f
                    .celulas
                    .iter()
                    .map(|c| {
                        let pos = t.grade[usize::from(c.row)][usize::from(c.col)];
                        (format!("{pos:?}").to_uppercase(), (c.row, c.col))
                    })
                    .collect();
                out.push((f.id.0.clone(), cells, grid));
            }
        }
        assert!(out.len() >= 8, "o pack de exemplo tem 8 formacoes");
        out
    }

    /// Na Tatica (campo em pe, 470 x 680 px como no prototipo) cada funcao cai
    /// no lado e na linha certos, e nenhuma camisa com nome (80 x 62 px) cobre
    /// outra; ao vivo (720 x 410 px) os discos de 26 px nao se tocam e cada
    /// lado fica espelhado.
    #[test]
    fn cada_funcao_no_lugar_certo_em_toda_formacao_do_pack() {
        for (id, cells, grid) in pack_formations() {
            // Tatica: x = faixa, y = 100 - profundidade (o proprio gol embaixo)
            let mut spots = vec![("GOL".to_owned(), TACTICS.spot(None, grid))];
            spots.extend(
                cells
                    .iter()
                    .map(|(p, c)| (p.clone(), TACTICS.spot(Some(*c), grid))),
            );
            let depth_of = |set: &[&str]| -> Vec<f32> {
                spots
                    .iter()
                    .filter(|(p, _)| set.contains(&p.as_str()))
                    .map(|(_, v)| v.y)
                    .collect()
            };
            for (p, v) in &spots {
                match p.as_str() {
                    "LE" | "PE" => assert!(v.x < 30.0, "{id}: {p} fora da esquerda {v:?}"),
                    "LD" | "PD" => assert!(v.x > 70.0, "{id}: {p} fora da direita {v:?}"),
                    "ALA" => assert!((v.x - 50.0).abs() > 30.0, "{id}: ALA no meio {v:?}"),
                    "GOL" | "ZAG" | "VOL" | "MEI" | "CA" => {
                        assert!((v.x - 50.0).abs() < 25.0, "{id}: {p} no corredor {v:?}")
                    }
                    _ => {}
                }
            }
            // linhas: goleiro < defesa < volante/meio < ataque
            let max = |v: Vec<f32>| v.into_iter().fold(f32::MIN, f32::max);
            let min = |v: Vec<f32>| v.into_iter().fold(f32::MAX, f32::min);
            let gk = depth_of(&["GOL"])[0];
            let def = depth_of(&["ZAG", "LE", "LD"]);
            let mid = depth_of(&["VOL", "MC", "MEI"]);
            let att = depth_of(&["CA", "SA", "PE", "PD"]);
            assert!(gk < min(def.clone()), "{id}: goleiro a frente da defesa");
            if !mid.is_empty() {
                assert!(max(def) < min(mid.clone()), "{id}: defesa a frente do meio");
                assert!(min(att) > min(mid), "{id}: ataque atras do meio");
            }
            for (i, (pa, a)) in spots.iter().enumerate() {
                for (pb, b) in &spots[i + 1..] {
                    let (dx, dy) = ((a.x - b.x).abs() * 4.7, (a.y - b.y).abs() * 6.8);
                    assert!(
                        dx >= 80.0 || dy >= 62.0,
                        "{id}: {pa} e {pb} se cobrem ({dx:.0} x {dy:.0} px)"
                    );
                }
            }

            // ao vivo: o mandante ataca para a direita, o visitante espelhado
            let p = Pitch::new(
                [team(100, &as_ref(&cells)), team(200, &as_ref(&cells))],
                grid,
            );
            for side in 0..2 {
                for (i, v) in p.shape[side].iter().enumerate() {
                    let pos = cells
                        .iter()
                        .zip(1..)
                        .find(|(_, k)| p.ids[side][i] == side as u32 * 100 + 100 + k)
                        .map_or("GOL", |((pos, _), _)| pos.as_str());
                    // a esquerda de quem ataca: em cima no mandante, embaixo no visitante
                    let top = v.y < 50.0;
                    match pos {
                        "LE" | "PE" => assert_eq!(top, side == 0, "{id}: {pos} lado {side}"),
                        "LD" | "PD" => assert_eq!(top, side == 1, "{id}: {pos} lado {side}"),
                        _ => {}
                    }
                    // o goleiro fica na propria area
                    if pos == "GOL" {
                        assert!(Pitch::d_of(side, *v) < AREA_D, "{id}: goleiro fora da area");
                    }
                    for w in &p.shape[side][i + 1..] {
                        let px = ((*v - *w) * Vec2::new(1.0, ASPECT)).length() * 7.2;
                        assert!(px >= 28.0, "{id}: discos a {px:.0} px");
                    }
                }
            }
        }
    }

    fn as_ref(cells: &[(String, (u8, u8))]) -> Vec<(&str, (u8, u8))> {
        cells.iter().map(|(p, c)| (p.as_str(), *c)).collect()
    }
}
